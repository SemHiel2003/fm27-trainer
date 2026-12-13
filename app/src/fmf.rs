//! Read a single FM27 training schedule. No paths in the archive are extracted.
//! The archive layout follows tools/fmf_unpack.py. The day records are described in #8.
use anyhow::{Context, Result, ensure};
use ctr::cipher::{KeyIvInit, StreamCipher};
use std::io::Read;
use std::path::Path;

pub type Slots = [[Option<u16>; 3]; 7];

#[derive(Clone, Debug)]
pub struct Schedule {
    pub name: String,
    pub days: Slots,
}

fn unpack(bytes: &[u8], limit: usize) -> Result<Vec<u8>> {
    let mut decoder = zstd::stream::read::Decoder::new(bytes)?;
    decoder.window_log_max(21)?;
    let mut out = Vec::new();
    decoder.take(limit as u64 + 1).read_to_end(&mut out)?;
    ensure!(out.len() <= limit, "Oversized FMF entry");
    Ok(out)
}

fn take<'a>(input: &mut &'a [u8], len: usize) -> Result<&'a [u8]> {
    input.split_off(..len).context("Truncated FMF")
}

fn num(input: &mut &[u8]) -> Result<usize> {
    Ok(u32::from_le_bytes(take(input, 4)?.try_into()?) as usize)
}

fn string<'a>(input: &mut &'a [u8]) -> Result<&'a [u8]> {
    let size = num(input)?;
    take(input, size)
}

fn parse(data: &[u8]) -> Result<Slots> {
    ensure!(
        matches!(data.get(2..6), Some(b"afe." | b"fmf.")),
        "Expected a Football Manager archive"
    );
    let offset = usize::try_from(u64::from_le_bytes(
        data.get(9..17)
            .context("Missing archive index")?
            .try_into()?,
    ))?;
    let index = data.get(offset..).context("Invalid archive index")?;
    ensure!(index.get(11..15) == Some(b"fmf."), "Invalid FMF directory");
    let manifest = unpack(index.get(18..).context("Missing FMF index")?, 256 * 1024)?;
    let mut input = manifest.as_slice();
    string(&mut input)?;
    let count = num(&mut input)?;
    ensure!(count <= 128, "Expected a single training schedule");
    let mut found = None;
    for _ in 0..count {
        string(&mut input)?;
        let ext = string(&mut input)?;
        let sizes = take(&mut input, 40)?;
        if !ext.eq_ignore_ascii_case(b".tsc") {
            continue;
        }
        ensure!(found.is_none(), "This archive contains several schedules");
        let value = |p| -> Result<usize> {
            Ok(usize::try_from(u64::from_le_bytes(
                sizes[p..p + 8].try_into()?,
            ))?)
        };
        let start = value(0)?
            .checked_add(26)
            .context("Invalid schedule offset")?;
        let size = value(8)?;
        let raw_len = value(16)?;
        ensure!(size <= 65536 && raw_len <= 65536, "Schedule exceeds 64 KiB");
        let end = start.checked_add(size).context("Invalid schedule length")?;
        ensure!(end <= offset + 9, "Schedule overlaps the index");
        let rec = data.get(start..end).context("Missing schedule")?;
        let plain = if &data[2..6] == b"afe." {
            ensure!(
                rec.len() >= 40 && rec[..8] == [16, 0, 0, 0, 16, 0, 0, 0],
                "Unknown FMF encryption format"
            );
            let mut plain = rec[40..].to_vec();
            let mut cipher =
                ctr::Ctr128BE::<aes::Aes128>::new_from_slices(&rec[8..24], &rec[24..40])
                    .map_err(|_| anyhow::anyhow!("Invalid FMF key lengths"))?;
            cipher.apply_keystream(&mut plain);
            plain
        } else {
            rec.to_vec()
        };
        let tsc = unpack(&plain, raw_len)?;
        ensure!(tsc.len() == raw_len, "Incomplete schedule");
        found = Some(parse_week(&tsc)?);
    }
    found.context("No training schedule (.tsc) found")
}

fn parse_week(bytes: &[u8]) -> Result<Slots> {
    ensure!(bytes.get(2..6) == Some(b"cst."), "Unknown training format");
    let mut out = [[None; 3]; 7];
    for (day, dest) in bytes
        .get(14..70)
        .context("Incomplete training week")?
        .chunks_exact(8)
        .zip(&mut out)
    {
        ensure!(day[0] == 4 && day[7] == 0, "Invalid training day");
        for (pair, slot) in day[1..7].chunks_exact(2).zip(dest) {
            let code = u16::from_le_bytes([pair[0], pair[1]]);
            *slot = match code {
                0..=7 | 100..=108 | 200..=203 | 300..=304 | 400..=401 => Some(code),
                402 | 500 | 600 | 65535 => None, // FM keeps these slots
                _ => anyhow::bail!("Unsupported session code {code}"),
            };
        }
    }
    ensure!(
        out.iter().flatten().any(Option::is_some),
        "No playable sessions"
    );
    Ok(out)
}

pub fn read(path: &Path) -> Result<Schedule> {
    ensure!(
        path.extension()
            .is_some_and(|s| s.eq_ignore_ascii_case("fmf")),
        "Select an FM27 .fmf file"
    );
    let f = std::fs::File::open(path)?;
    ensure!(f.metadata()?.is_file(), "Select a regular .fmf file");
    let mut data = Vec::new();
    f.take(1_048_577).read_to_end(&mut data)?;
    ensure!(data.len() <= 1_048_576, "Schedule exceeds 1 MiB");
    let name = path
        .file_stem()
        .context("Missing file name")?
        .to_string_lossy()
        .chars()
        .filter(|c| !c.is_control())
        .take(60)
        .collect();
    Ok(Schedule {
        name,
        days: parse(&data)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn archive(encrypted: bool) -> Vec<u8> {
        let mut week = vec![3, 1, b'c', b's', b't', b'.', 3, 0, 5, 1, 0, 0, 0, 1];
        for i in 0..7u8 {
            week.extend([4, i, 0, 44, 1, 88, 2, 0]);
        }
        let mut payload = zstd::encode_all(week.as_slice(), 1).unwrap();
        if encrypted {
            let mut cipher = ctr::Ctr128BE::<aes::Aes128>::new(&[5; 16].into(), &[6; 16].into());
            cipher.apply_keystream(&mut payload);
            payload = [
                &[16, 0, 0, 0, 16, 0, 0, 0][..],
                &[5; 16],
                &[6; 16],
                &payload,
            ]
            .concat();
        }
        let mut result = vec![0; 26];
        result[2..6].copy_from_slice(if encrypted { b"afe." } else { b"fmf." });
        result.extend(&payload);
        let offset = result.len() - 9;
        result[9..17].copy_from_slice(&(offset as u64).to_le_bytes());
        result.extend([2, 1, b'f', b'm', b'f', b'.', 0, 0, 0]);
        let mut index = vec![
            0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 4, 0, 0, 0, b'.', b't', b's', b'c',
        ];
        for n in [0, payload.len() as u64, week.len() as u64, 0, 0] {
            index.extend(n.to_le_bytes());
        }
        result.extend(zstd::encode_all(index.as_slice(), 1).unwrap());
        result
    }
    #[test]
    fn encrypted_and_plain_schedules() {
        for encrypted in [true, false] {
            let bytes = archive(encrypted);
            let days = parse(&bytes).unwrap();
            assert_eq!(days[6], [Some(6), Some(300), None]);
            for end in 0..bytes.len() {
                assert!(parse(&bytes[..end]).is_err());
            }
        }
    }
    #[test]
    fn invalid_day_and_forbidden_session_are_rejected() {
        let mut days = vec![0; 70];
        days[2..6].copy_from_slice(b"cst.");
        for day in days[14..].chunks_exact_mut(8) {
            day[0] = 4;
        }
        assert!(parse_week(&days).is_ok());
        days[15] = 204;
        assert!(parse_week(&days).is_err());
        days[15] = 200;
        days[69] = 1;
        assert!(parse_week(&days).is_err());
    }
}
