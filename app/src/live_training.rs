//! Training automatisch in FM zetten: de kalender van FM lezen (via de module), elke komende
//! week plannen met de echte wedstrijddagen en de huidige Tactical Effectiveness, en de
//! sessies terugschrijven. Alleen dagen ná de spel-datum; wedstrijd- en reisdagen blijven van FM.

use anyhow::{Context, Result};
use chrono::{Datelike, Duration, NaiveDate};
use serde_json::{Value, json};
use std::collections::HashSet;

use crate::agent;
use crate::model::{self, Effectiveness};
use crate::planner::{self, CalendarWeek, PlannerSettings, WeekKind};

#[derive(Clone, Debug)]
pub struct WeekPreview {
    pub start: NaiveDate,
    /// FM's naam voor het schema van deze week ("Tactical Focus - Balanced", "Full Week of Rest", …).
    pub name: String,
    /// Rustweek (vakantie): die laat de app altijd aan FM.
    pub rest: bool,
    pub matches: usize,
    pub focus: String,
    pub current: Vec<[u16; 3]>,
    pub planned: Vec<[u16; 3]>,
    pub editable: [bool; 7],
    pub written: usize,
}

#[derive(Clone, Debug, Default)]
pub struct Outcome {
    pub today: Option<NaiveDate>,
    pub weeks: Vec<WeekPreview>,
    pub written_days: usize,
}

fn fm_date(v: &Value) -> Option<NaiveDate> {
    NaiveDate::from_yo_opt(v.get("year")?.as_i64()? as i32, v.get("doy")?.as_u64()? as u32)
}

// Bescherm wedstrijd, reis en onbekende dagen. Een 600 is een geblokkeerd vak,
// bijvoorbeeld vóór het begin van een interlandperiode of op een parttime trainingsdag.
fn plan_day(cur: [u16; 3], slots: &[String; 3], national: bool) -> Option<[u16; 3]> {
    if is_match_or_travel(&cur) || cur == [600; 3] || cur.iter().any(|c| model::session_by_code(*c).is_none()) {
        return None;
    }
    let mut next = cur;
    for (i, slot) in slots.iter().enumerate() {
        if cur[i] == 600 { continue; }
        let Some(code) = model::session_code(slot) else { continue };
        next[i] = match (national, code) {
            (_, 0..=7 | 100..=108) => code,
            (false, 200..=203 | 300..=304 | 400..=401) => code,
            (true, 300) => 305, // Rest (IM)
            (true, 301) => 306, // Recovery (IM)
            (true, 302..=304) => 307, // Light Conditioning (IM)
            _ => cur[i], // geen individuele ontwikkeling bij de nationale ploeg
        };
    }
    Some(next)
}

fn planned_day(cur: [u16; 3], planner: &[String; 3], custom: Option<&[Option<u16>; 3]>, national: bool) -> Option<[u16; 3]> {
    if !national && let Some(sessions) = custom {
        // An unchecked slot stays as FM set it. Apply the planner's session allowlist and day guards too.
        let slots = sessions.map(|s| s.and_then(model::session_by_code).unwrap_or_default().to_owned());
        return plan_day(cur, &slots, false);
    }
    plan_day(cur, planner, national)
}

#[derive(serde::Deserialize)]
struct Calendar {
    today: Value,
    #[serde(default)]
    national: bool,
    weeks: Vec<Week>,
}

#[derive(serde::Deserialize)]
struct Week {
    start: Value,
    days: [[u16; 3]; 7],
    name: Option<String>,
    addr: String,
}

fn is_match_or_travel(d: &[u16; 3]) -> bool {
    d.iter().any(|c| *c == 500 || *c == 402)
}

fn kind_for(start: NaiveDate) -> WeekKind {
    let mid = start + Duration::days(3);
    match (mid.month(), mid.day()) {
        (6, 20..) => WeekKind::PreSeasonEarly,
        (7, 1..=10) => WeekKind::PreSeasonEarly,
        (7, 11..=21) => WeekKind::PreSeasonMid,
        (7, _) => WeekKind::PreSeasonLate,
        _ => WeekKind::Season,
    }
}

/// Plant de komende weken; schrijft ze naar FM als `write`. Met `skip` worden weken die
/// al eerder ingepland zijn overgeslagen (automatische modus).
///
/// Elke week wordt gepland met een geschatte stand van de Tactical Areas: na elke week telt de app de
/// geplande sessies op (en een beetje verval voor wat niet getraind is), zodat de focus over de weken
/// meeschuift in plaats van elke week dezelfde drie gebieden te trainen. Rustweken ("Full Week of
/// Rest") blijven van FM.
pub fn run(eff: &Effectiveness, settings: &PlannerSettings, write: bool, skip: &HashSet<NaiveDate>, custom: &crate::custom::Assignments) -> Result<Outcome> {
    let data = agent::request(json!({"cmd": "training_weeks"})).context("training calendar")?;
    plan_calendar(data, eff, settings, write, skip, custom, agent::request)
}

fn plan_calendar(
    data: Value, eff: &Effectiveness, settings: &PlannerSettings, write: bool,
    skip: &HashSet<NaiveDate>, custom: &crate::custom::Assignments,
    mut submit: impl FnMut(Value) -> Result<Value>,
) -> Result<Outcome> {
    let Calendar { today, national, weeks } = serde_json::from_value(data).context("invalid training calendar")?;
    let today = fm_date(&today).context("game date")?;
    anyhow::ensure!(!weeks.is_empty(), "FM returned an empty calendar");
    let mut settings = settings.clone();
    if national {
        settings.more_individual = false;
        settings.ball_work = false;
    }

    let mut out = Outcome { today: Some(today), ..Default::default() };
    let mut proj = eff.clone();
    for (i, week) in weeks.iter().enumerate() {
        let start = &fm_date(&week.start).context("invalid week date")?;
        let cur = week.days.to_vec();
        if *start + Duration::days(6) <= today {
            continue; // week is voorbij
        }
        let name = week.name.clone().unwrap_or_default();
        let rest = name.contains("Full Week of Rest") || cur.iter().flatten().all(|c| matches!(c, 300 | 305 | 600));
        if rest {
            out.weeks.push(WeekPreview {
                start: *start,
                name: name.clone(),
                rest: true,
                matches: 0,
                focus: "Full Week of Rest".into(),
                current: cur.clone(),
                planned: cur.clone(),
                editable: [false; 7],
                written: 0,
            });
            continue;
        }
        let mut matches = [false; 7];
        for d in 0..7 {
            matches[d] = cur[d].contains(&500);
        }
        let prev_sun = i > 0 && fm_date(&weeks[i - 1].start) == Some(*start - Duration::days(7)) && weeks[i - 1].days[6].contains(&500);
        let next_mon = weeks.get(i + 1).is_some_and(|w| fm_date(&w.start) == Some(*start + Duration::days(7)) && w.days[0].contains(&500));
        let cw = CalendarWeek { start: *start, kind: kind_for(*start), matches, note: String::new() };
        let plan = planner::plan_week(&cw, prev_sun, next_mon, &proj, &settings, i as u32 + 1);
        let imported = if national { None } else { custom.get(*start) };
        let mut planned = cur.clone();
        let mut editable = [false; 7];
        for d in 0..7 {
            let date = *start + Duration::days(d as i64);
            if date > today {
                let around_match = (if d == 0 { prev_sun } else { matches[d - 1] })
                    || (if d == 6 { next_mon } else { matches[d + 1] });
                let slots = imported.filter(|_| !(custom.match_rhythm && around_match)).map(|week| &week.days[d]);
                if let Some(next) = planned_day(cur[d], &plan.days[d].slots, slots, national) {
                    editable[d] = true;
                    planned[d] = next;
                }
            }
        }
        // geschatte vooruitgang: de volgende week mikt op wat dan het zwakst is
        for f in crate::model::Factor::TACTICAL_AREAS {
            let code = model::session_code(f.label());
            let n = planned.iter().zip(editable).filter(|(_, active)| *active)
                .flat_map(|(day, _)| day).filter(|&&slot| Some(slot) == code).count();
            let mut v = proj.get(f);
            for _ in 0..n {
                v += settings.gain_per_session * (1.0 - v / 105.0).max(0.0);
            }
            if n == 0 {
                v -= settings.decay_per_week;
            }
            proj.set(f, v);
        }

        let mut written = 0;
        if write && !skip.contains(start) && planned != cur {
            let req = json!({
                "cmd": "set_week",
                "addr": week.addr,
                "original": cur,
                "start": {"year": start.year(), "doy": start.ordinal()},
                "days": planned,
            });
            let r = submit(req).with_context(|| format!("week van {start} schrijven"))?;
            written = r.get("days").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
            out.written_days += written;
        }
        out.weeks.push(WeekPreview {
            start: *start,
            name,
            rest: false,
            matches: matches.iter().filter(|m| **m).count(),
            focus: imported.map(|s| s.name.clone()).unwrap_or_else(|| plan.focus.to_string()),
            current: cur.clone(),
            planned,
            editable,
            written,
        });
    }
    Ok(out)
}

/// Korte naam voor in het overzicht.
pub fn short(code: u16) -> &'static str {
    match code {
        0 => "PS",
        1 => "BU",
        2 => "CC",
        3 => "IPS",
        4 => "LoE",
        5 => "PI",
        6 => "PT",
        7 => "OPS",
        100 => "PrAv",
        101 => "BallP",
        102 => "F3rd",
        103 => "DBlk",
        104 => "DPos",
        105 => "DEng",
        106 => "Cor",
        107 => "FK",
        108 => "Pen",
        200 => "ID",
        201 => "ABW",
        202 => "DBW",
        203 => "PBW",
        300 => "Rest",
        301 => "Rec",
        302 => "LCon",
        303 => "Con",
        304 => "HCon",
        400 => "Bond",
        401 => "Comm",
        402 => "Reis",
        500 => "MATCH",
        600 => "—",
        305 => "Rest",
        306 => "Rec",
        307 => "LCon",
        _ => "·",
    }
}

pub fn long(code: u16) -> String {
    model::session_by_code(code).map(str::to_string).unwrap_or_else(|| format!("code {code}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn custom_preview_matches_submission_and_skips_rest_and_today() {
        let start = NaiveDate::from_ymd_opt(2026, 12, 14).unwrap();
        let mut days = [[301,302,300];7];
        days[2] = [500,300,300];
        days[3] = [402,300,300];
        days[4][1] = 600;
        let calendar = json!({
            "today":{"year":2026,"doy":start.ordinal()},
            "weeks":[
                {"start":{"year":2026,"doy":start.ordinal()},"days":days,"addr":"first"},
                {"start":{"year":2026,"doy":start.ordinal()+7},"days":days,"name":"Full Week of Rest","addr":"rest"}
            ]
        });
        let mut custom = crate::custom::Assignments::default();
        custom.set_weeks(start, 2, &crate::fmf::Schedule {name:"C1".into(),days:[[Some(201),Some(202),None];7]});
        let run = |write, custom:&crate::custom::Assignments, calls:&mut Vec<Value>| {
            plan_calendar(calendar.clone(), &Effectiveness::default(), &PlannerSettings::default(), write,
                &HashSet::new(), custom, |req| {calls.push(req);Ok(json!({"days":4}))}).unwrap()
        };
        let mut calls = vec![];
        let preview = run(false,&custom,&mut calls);
        assert!(calls.is_empty());
        let week = &preview.weeks[0];
        assert_eq!(week.focus,"C1");
        assert_eq!(week.planned[0], days[0]);
        assert_eq!(week.planned[1], [201,202,300]);
        assert_eq!(week.planned[2..4], days[2..4]);
        assert_eq!(week.planned[4], [201,600,300]);
        assert_eq!(preview.weeks[1].planned,days);
        assert_eq!(run(true,&custom,&mut calls).written_days,4);
        assert_eq!(calls.len(),1);
        assert_eq!(calls[0]["days"], json!(week.planned));
        assert_eq!(calls[0]["original"], json!(days));
        custom.match_rhythm=true;
        let around=run(false,&custom,&mut calls);
        let planner=run(false,&Default::default(),&mut calls);
        assert_eq!(around.weeks[0].planned[1],planner.weeks[0].planned[1]);
    }

    #[test]
    fn imported_days_keep_fm_choices_and_match_protections() {
        let custom = [Some(201), None, Some(203)];
        let slots = ["Rest".into(), "Recovery".into(), "Rest".into()];
        let day = |cur| planned_day(cur, &slots, Some(&custom), false);
        assert_eq!(day([300, 301, 600]), Some([201, 301, 600]));
        assert_eq!(day([300, 402, 300]), None);
        assert_eq!(day([300, 500, 300]), None);
        assert_eq!(day([300, 900, 300]), None);
        assert_eq!(planned_day([305;3], &slots, Some(&custom), true), Some([305,306,305]));
        assert_eq!(planned_day([300;3], &slots, None, false), Some([300,301,300]));
    }

    #[test]
    fn calendar_respects_blocked_slots_and_international_sessions() {
        let slots = ["Individual Development".into(), "Recovery".into(), "Rest".into()];
        assert_eq!(plan_day([305; 3], &slots, true), Some([305, 306, 305]));
        assert_eq!(plan_day([600, 300, 300], &slots, false), Some([600, 301, 300]));
        assert_eq!(plan_day([300; 3], &slots, false), Some([200, 301, 300]));
        for code in [402, 500, 599, 600, 65535] {
            assert_eq!(plan_day([code; 3], &slots, false), None);
        }
        let pink = ["Technical - Chance Creation".into(), "Transition - Press".into(), "Rest".into()];
        assert_eq!(plan_day([300; 3], &pink, false), Some([300; 3]));
    }
}
