//! A counter, Pinia style: the store is plain Rust (`ui/counter.rs`), the UI
//! is `ui/app.rui`. Nothing here touches the UI: rui sees what the actions
//! changed and redraws just that.

rui::main!("app");

#[cfg(test)]
mod tests {
    use super::ui;
    use rui::View;

    /// The labels on screen after syncing and laying out.
    fn shown(s: &mut ui::UiState) -> Vec<String> {
        s.sync();
        s.layout(560.0, 640.0, &mut |t, size, _, _| {
            [t.chars().count() as f32 * size * 0.5, size * 1.3]
        });
        s.texts()
            .iter()
            .filter(|t| t.y > -1.0e8 && !t.text.is_empty())
            .map(|t| t.text.to_string())
            .collect()
    }

    #[test]
    fn actions_update_the_ui() {
        let mut s = ui::UiState::new();
        let start = shown(&mut s);
        assert!(start.contains(&"is even".into()), "{start:?}");
        assert!(start.iter().any(|t| t.starts_with("Nothing yet")));
        assert!(
            !start.contains(&"Reset".into()),
            "hidden until something happens"
        );
        assert!(!s.sync(), "nothing changed");

        // A click on the second step chip, then on "+": the .rui actions.
        assert!(s.action("counter.pick_step", Some(2)));
        assert!(s.action("counter.increment", None));
        let after = shown(&mut s);
        assert_eq!(s.counter.count, 5);
        assert_eq!(s.counter.double(), 10);
        for want in ["5", "is odd", "10", "+ 5 → 5", "Reset", "1"] {
            assert!(after.contains(&want.into()), "missing {want} in {after:?}");
        }
        assert!(!after.iter().any(|t| t.starts_with("Nothing yet")));

        s.counter.reset();
        let reset = shown(&mut s);
        assert!(
            reset.contains(&"0".into()) && !reset.contains(&"Reset".into()),
            "{reset:?}"
        );
    }
}
