//! Optional club schedules. Assignments live only for the selected team and connection.
use crate::{
    fmf::{self, Schedule},
    fmterms::fm,
    i18n,
    live_training::Outcome,
    model, t, theme,
};
use chrono::{Duration, NaiveDate};
use eframe::egui::{self, Ui};
use std::collections::BTreeMap;
use std::path::PathBuf;

#[derive(Clone, Default)]
pub struct Assignments {
    weeks: BTreeMap<NaiveDate, Schedule>,
    rotation: Option<(NaiveDate, Vec<Schedule>)>,
    pub match_rhythm: bool,
}

impl Assignments {
    pub fn active(&self) -> bool {
        self.rotation.is_some() || !self.weeks.is_empty()
    }

    pub fn get(&self, date: NaiveDate) -> Option<&Schedule> {
        self.weeks.get(&date).or_else(|| {
            let (anchor, pattern) = self.rotation.as_ref()?;
            let days = (date - *anchor).num_days();
            if days < 0 || days % 7 != 0 || pattern.is_empty() {
                return None;
            }
            pattern.get((days / 7) as usize % pattern.len())
        })
    }

    pub(crate) fn set_weeks(&mut self, date: NaiveDate, n: u32, week: &Schedule) {
        for i in 0..n {
            if let Some(key) = date.checked_add_signed(Duration::weeks(i as i64)) {
                self.weeks.insert(key, week.clone());
            }
        }
    }
}

#[derive(Default)]
pub struct Editor {
    library: Vec<Schedule>,
    originals: Vec<fmf::Slots>,
    selected: usize,
    error: String,
    expanded: bool,
    start: Option<NaiveDate>,
    count: u32,
}

impl Editor {
    pub fn import(&mut self, files: Vec<PathBuf>) {
        if files.is_empty() {
            return;
        }
        self.expanded = true;
        self.error.clear();
        let mut files = files;
        files.sort();
        for path in files {
            if self.library.len() >= 32 {
                self.error.push_str(t!(
                    "Maximaal 32 schema’s.",
                    "Maximum 32 schedules.",
                    "Máximo de 32 planos."
                ));
                break;
            }
            match fmf::read(&path) {
                Ok(week) => {
                    self.selected = self.library.len();
                    self.originals.push(week.days);
                    self.library.push(week);
                }
                Err(e) => {
                    self.error = format!(
                        "{} · {e}",
                        path.file_name().unwrap_or_default().to_string_lossy()
                    );
                    break;
                }
            }
        }
    }

    /// Return true only if the active plan changed. Importing alone never schedules a write.
    pub fn show(
        &mut self,
        ui: &mut Ui,
        current: &mut Assignments,
        preview: Option<&Outcome>,
        connected: bool,
    ) -> bool {
        let mut changed = false;
        theme::card(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(theme::h2(t!(
                    "Eigen schema’s",
                    "Custom schedules",
                    "Planos personalizados"
                )));
                #[cfg(any(target_os = "macos", windows))]
                if theme::small_button(
                    ui,
                    t!("Importeer .fmf", "Import .fmf", "Importar .fmf"),
                    true,
                )
                .clicked()
                {
                    let mut dialog = rfd::FileDialog::new().add_filter("FM27", &["fmf"]);
                    let schedules = crate::fm_user_dir().join("schedules");
                    if schedules.is_dir() {
                        dialog = dialog.set_directory(schedules);
                    }
                    if let Some(files) = dialog.pick_files() {
                        self.import(files);
                    }
                }
                if !self.library.is_empty()
                    && theme::small_button(
                        ui,
                        if self.expanded {
                            t!("Inklappen", "Collapse", "Recolher")
                        } else {
                            t!("Bewerken", "Edit", "Editar")
                        },
                        true,
                    )
                    .clicked()
                {
                    self.expanded = !self.expanded;
                }
                if current.active()
                    && theme::small_button(
                        ui,
                        t!(
                            "Terug naar planner",
                            "Reset to planner",
                            "Voltar ao planejador"
                        ),
                        true,
                    )
                    .clicked()
                {
                    *current = Assignments::default();
                    changed = true;
                }
            });
            if !self.error.is_empty() {
                ui.colored_label(theme::WARNING, &self.error);
            }
            if let Some((date, list)) = &current.rotation {
                let pattern = list
                    .iter()
                    .map(|w| w.name.as_str())
                    .collect::<Vec<_>>()
                    .join(" → ");
                ui.label(theme::dim(format!(
                    "{} {date}  ·  {pattern}",
                    t!("Herhaal vanaf", "Repeat from", "Repetir a partir de")
                )));
            }
            if !current.weeks.is_empty() {
                ui.label(theme::dim(format!(
                    "{} · {}",
                    t!("Losse weken", "Week overrides", "Semanas específicas"),
                    current.weeks.len()
                )))
                .on_hover_text(
                    current
                        .weeks
                        .iter()
                        .map(|(d, w)| format!("{d} · {}", w.name))
                        .collect::<Vec<_>>()
                        .join("\n"),
                );
            }
            if self.library.is_empty() {
                ui.label(theme::dim(t!(
                    "Sleep een FM27-trainingsschema hierheen.",
                    "Drop an FM27 training schedule here.",
                    "Arraste um plano de treino do FM27 para cá."
                )));
                return;
            }
            if !self.expanded {
                return;
            }
            ui.add_space(6.);
            ui.horizontal_wrapped(|ui| {
                egui::ComboBox::from_id_salt("fmf-library")
                    .width(242.)
                    .selected_text(&self.library[self.selected].name)
                    .show_ui(ui, |ui| {
                        for (n, item) in self.library.iter().enumerate() {
                            ui.selectable_value(&mut self.selected, n, &item.name);
                        }
                    });
                let i = self.selected;
                if theme::small_button(ui, "↑", i > 0).clicked() {
                    self.library.swap(i, i - 1);
                    self.originals.swap(i, i - 1);
                    self.selected -= 1;
                }
                if theme::small_button(ui, "↓", i + 1 < self.library.len()).clicked() {
                    self.library.swap(i, i + 1);
                    self.originals.swap(i, i + 1);
                    self.selected += 1;
                }
                if theme::small_button(
                    ui,
                    t!(
                        "Verwijder uit lijst",
                        "Remove from list",
                        "Retirar da lista"
                    ),
                    true,
                )
                .clicked()
                {
                    self.library.remove(i);
                    self.originals.remove(i);
                    self.selected = i.saturating_sub(1);
                }
            });
            let Some(template) = self.library.get_mut(self.selected) else {
                return;
            };
            ui.label(theme::dim(t!(
                "Vink uit om de keuze van FM te behouden.",
                "Untick a slot to keep FM’s choice.",
                "Desmarque para manter a escolha do FM."
            )));
            egui::Grid::new("fmf-days")
                .num_columns(4)
                .spacing([14., 4.])
                .show(ui, |ui| {
                    for (i, day) in template.days.iter_mut().enumerate() {
                        ui.label(theme::label_strong(i18n::weekday_short(i)));
                        for (j, slot) in day.iter_mut().enumerate() {
                            let original = self.originals[self.selected][i][j];
                            let mut on = slot.is_some();
                            let name = original
                                .and_then(model::session_by_code)
                                .map(fm)
                                .unwrap_or("FM");
                            ui.add_enabled(original.is_some(), egui::Checkbox::new(&mut on, name));
                            *slot = if on { original } else { None };
                        }
                        ui.end_row();
                    }
                });
            let dates: Vec<_> = preview
                .into_iter()
                .flat_map(|o| o.weeks.iter())
                .filter(|w| !w.rest && w.editable.contains(&true))
                .map(|w| w.start)
                .collect();
            if !connected || dates.is_empty() {
                ui.label(theme::dim(t!(
                    "Maak eerst een voorbeeld voor je club.",
                    "Preview your club calendar first.",
                    "Veja a prévia do calendário do clube primeiro."
                )));
                return;
            }
            if !self.start.is_some_and(|s| dates.contains(&s)) {
                self.start = dates.first().copied();
            }
            let Some(start) = self.start.as_mut() else {
                return;
            };
            self.count = self.count.clamp(1, 52);
            ui.horizontal_wrapped(|ui| {
                egui::ComboBox::from_id_salt("fmf-date")
                    .selected_text(i18n::date(*start))
                    .show_ui(ui, |ui| {
                        for date in dates {
                            ui.selectable_value(start, date, i18n::date(date));
                        }
                    });
                ui.add(egui::DragValue::new(&mut self.count).range(1..=52));
                ui.label(t!("weken", "weeks", "semanas"));
                if theme::small_button(ui, t!("Wijs toe", "Assign", "Atribuir"), true).clicked() {
                    current.set_weeks(*start, self.count, template);
                    changed = true;
                }
                if theme::small_button(
                    ui,
                    t!("Als standaard", "Set as default", "Usar como padrão"),
                    true,
                )
                .clicked()
                {
                    current.rotation = Some((*start, vec![template.clone()]));
                    changed = true;
                }
            });
            ui.horizontal_wrapped(|ui| {
                if theme::small_button(
                    ui,
                    t!("Herhaal lijst", "Repeat list", "Repetir lista"),
                    self.library.len() > 1,
                )
                .clicked()
                {
                    current.rotation = Some((*start, self.library.clone()));
                    changed = true;
                }
                ui.label(theme::dim(
                    self.library
                        .iter()
                        .map(|w| w.name.as_str())
                        .collect::<Vec<_>>()
                        .join(" → "),
                ));
            });
            if ui
                .checkbox(
                    &mut current.match_rhythm,
                    t!(
                        "Laat de planner de dag voor en na wedstrijden kiezen",
                        "Let the planner handle the day before and after each match",
                        "Usar o planejador nos dias antes e depois dos jogos"
                    ),
                )
                .changed()
                && current.active()
            {
                changed = true;
            }
            ui.label(theme::dim(t!("Voor deze verbinding. Losse weken gaan voor. Wijs na bewerken opnieuw toe. Controleer het voorbeeld en pas toe.","This connection only. Week overrides take priority. Reassign after editing, then preview and apply.","Só nesta conexão. Semanas específicas têm prioridade. Atribua novamente após editar, confira e aplique.")));
        });
        changed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn overrides_do_not_shift_rotation_when_weeks_roll_off() {
        let start = NaiveDate::from_ymd_opt(2026, 12, 14).unwrap();
        let week = |s: &str| Schedule {
            name: s.into(),
            days: [[None; 3]; 7],
        };
        let mut rules = Assignments {
            rotation: Some((start, vec![week("A"), week("B")])),
            ..Default::default()
        };
        rules.set_weeks(start + Duration::weeks(1), 2, &week("C"));
        let names: Vec<_> = (-1..5)
            .map(|i| {
                rules
                    .get(start + Duration::weeks(i))
                    .map(|s| s.name.as_str())
            })
            .collect();
        assert_eq!(
            names,
            [None, Some("A"), Some("C"), Some("C"), Some("B"), Some("A")]
        );
    }
}
