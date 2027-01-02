//! A choice is presentation state. The only worker this view can replace is a reader.
use super::*;

#[derive(Default)]
pub(super) struct Choices {
    // None preserves the original, implicit single-column export.
    requested: Option<Vec<String>>,
    pub(super) current: usize,
    pub(super) loading: bool,
    pub(super) cursor: Option<usize>,
    pub(super) one_row: bool,
    pub(super) sources: bool,
}

impl Choices {
    pub(super) fn explicit(&self) -> bool {
        self.requested.is_some()
    }
    fn names(&self, plan: &Plan) -> Vec<String> {
        self.requested
            .clone()
            .unwrap_or_else(|| vec![plan.column().to_owned()])
    }
    fn change(&mut self, ui: &mut Ui, plan: &Plan) -> bool {
        let mut selected = self.names(plan);
        let mut changed = false;
        ui.horizontal_wrapped(|ui| {
            ui.strong("Count columns");
            if ui
                .small_button("All")
                .on_hover_text("Select all in file order   Alt+A")
                .clicked()
                || hot(ui, Key::A)
            {
                selected = plan.headings().to_vec();
                changed = true;
            }
            if ui
                .small_button("Restore primary")
                .on_hover_text("Return to the original single-column comparison   Alt+P")
                .clicked()
                || hot(ui, Key::P)
            {
                changed = self.requested.take().is_some();
                self.current = 0;
                self.one_row = false;
                return;
            }
            ui.separator();
            for heading in plan.headings() {
                let primary = heading == plan.column();
                let mut on = selected.contains(heading);
                let role = if primary { "planned" } else { "post hoc" };
                let check = ui
                    .add_enabled(
                        !on || selected.len() > 1,
                        egui::Checkbox::new(&mut on, format!("{heading}   ·   {role}")),
                    )
                    .on_disabled_hover_text("Select another column before removing the last one.");
                if check.changed() {
                    if on {
                        selected.push(heading.clone());
                    } else {
                        selected.retain(|n| n != heading);
                    }
                    changed = true;
                }
            }
            if changed {
                self.requested = Some(selected);
                self.current = 0;
            }
        });
        changed
    }
}

impl Workspace {
    pub(super) fn cancel_review(&mut self) {
        if self.columns.loading {
            // Drop the receiver too. Even if the result is already queued, it
            // cannot be delivered to the next experiment or selection.
            self.work = None;
            self.review = None;
            self.columns.loading = false;
            self.error = "Read cancelled. Choose columns or reload the saved counts.".to_owned();
        }
    }

    pub(super) fn load_review(&mut self, ctx: &Context) {
        self.cancel_review();
        if self.busy() {
            return;
        }
        let (Some(plan), Some(root)) = (self.plan.clone(), self.root.clone()) else {
            return;
        };
        let names = self.columns.names(&plan);
        let partial = self.partial;
        if self.page == Screen::Comparison && self.review.is_some() {
            self.columns.cursor = Some(self.row);
        }
        self.review = None;
        self.page = Screen::Comparison;
        self.columns.loading = true;
        self.start(Task::start(ctx, "Reading saved counts", move |stop| {
            let view = plan.review_until(&root, &names, &Selection::All, partial, stop)?;
            Ok(Event::Compared(Arc::new(view)))
        }));
    }

    pub(super) fn columns_bar(&mut self, ui: &mut Ui, ctx: &Context) -> Option<Arc<Review>> {
        let plan = self.plan.as_ref()?;
        if self.columns.change(ui, plan) {
            self.load_review(ctx);
            return None;
        }
        let Some(review) = self.review.clone() else {
            if !self.columns.loading && ui.button("Reload saved counts").clicked() {
                self.load_review(ctx);
            }
            return None;
        };
        if hot(ui, Key::J) {
            self.columns.current = (self.columns.current + 1) % review.reports.len();
            self.reset = true;
        }
        if self.columns.explicit() {
            ui.horizontal_wrapped(|ui| {
                kicker(ui, "View");
                for (i, r) in review.reports.iter().enumerate() {
                    if ui
                        .selectable_value(&mut self.columns.current, i, &r.column)
                        .on_hover_text("Switch curves and table   Alt+J")
                        .changed()
                    {
                        self.reset = true;
                    }
                }
                ui.separator();
                faint(
                    ui,
                    format!(
                        "Planned   {}    /    {} selected in export order",
                        review.primary,
                        review.reports.len()
                    ),
                );
            });
        }
        Some(review)
    }

    pub(super) fn sources(&mut self, ui: &mut Ui, review: &Review) {
        let report = &review.reports[self.columns.current];
        let n = review.traces.len();
        let row = report.rows[self.row];
        if hot(ui, Key::I) {
            self.columns.sources = !self.columns.sources;
        }
        if ui
            .selectable_label(
                self.columns.sources,
                format!(
                    "{}   {n} source tasks   /   row {row}   /   {}     Alt+I",
                    if self.columns.sources { "Hide" } else { "Show" },
                    report.column
                ),
            )
            .clicked()
        {
            self.columns.sources = !self.columns.sources;
        }
        if !self.columns.sources {
            return;
        }
        ScrollArea::both()
            .id_salt("experiment-origins")
            .max_height(192.)
            .show(ui, |ui| {
                egui::Grid::new("raw-values")
                    .striped(true)
                    .spacing(vec2(18., 5.))
                    .show(ui, |ui| {
                        for title in [
                            "Condition",
                            "Task",
                            "Seed",
                            "Count",
                            "Attempt",
                            "Raw row",
                            "Origin",
                        ] {
                            kicker(ui, title);
                        }
                        ui.end_row();
                        for (sample, trace) in report
                            .groups
                            .iter()
                            .flat_map(|g| &g.observations)
                            .zip(&review.traces)
                        {
                            for (i, (s, raw)) in trace.origins(row).enumerate() {
                                ui.label(&trace.condition);
                                ui.monospace(&sample.id);
                                ui.monospace(sample.seed.to_string()).on_hover_text(format!(
                                    "Replica {}   /   effective seed {}   /   selected attempt {}",
                                    trace.replica, trace.effective_seed, trace.selected
                                ));
                                ui.monospace(sample.counts[self.row].to_string());
                                ui.monospace(s.attempt.to_string()).on_hover_text(format!(
                                    "Parent   {}",
                                    s.parent
                                        .map_or_else(|| "none".to_owned(), |n| n.to_string())
                                ));
                                ui.monospace(raw.to_string());
                                let label = if i == 0 {
                                    "Used"
                                } else {
                                    "Shared endpoint copy"
                                };
                                ui.monospace(format!("{label}   {}", s.file.display()));
                                ui.end_row();
                            }
                        }
                    });
            });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;
    #[test]
    fn cancelling_a_reader_detaches_its_reply_but_keeps_other_work() {
        let ctx = Context::default();
        let mut w = Workspace::default();
        let (tx, rx) = mpsc::channel();
        let (ready, ack) = mpsc::channel();
        w.columns.loading = true;
        w.start(Task::start(&ctx, "Reading saved counts", move |stop| {
            rx.recv().unwrap();
            ready.send(task::stopped(stop)).unwrap();
            Ok(Event::Exported("obsolete".into()))
        }));
        w.cancel_review();
        assert!(w.review.is_none() && !w.busy());
        tx.send(()).unwrap();
        assert!(ack.recv_timeout(Duration::from_secs(5)).unwrap());
        assert!(w.poll(&ctx).is_none());
        w.start(Task::start(&ctx, "Saving", |_| {
            Ok(Event::Saved("new".into()))
        }));
        w.cancel_review();
        assert!(w.busy());
    }
}
