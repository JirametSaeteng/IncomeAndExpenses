//! Design tokens and the global stylesheet — as Rust constants.
//!
//! The hard guardrail for this project is *no standalone `.css` file*. Styles
//! live here as `&'static str` and are injected into the document head by
//! `document::Style` in [`crate::app::App`].
//!
//! Division of labour: anything reused, or needing a pseudo-class, media query,
//! or keyframe — none of which inline styles support — belongs in
//! [`GLOBAL_CSS`]. One-off values computed from data (a color that depends on
//! whether a balance is positive) stay as inline `style:` attributes.

/// Color tokens referenced from Rust when a value is chosen at runtime.
///
/// These intentionally duplicate the literals in [`GLOBAL_CSS`] rather than
/// reading CSS custom properties, because inline `style` attributes are built in
/// Rust before the browser resolves any variables.
pub mod color {
    pub const INCOME: &str = "#16a34a";
    pub const EXPENSE: &str = "#dc2626";
}

pub const GLOBAL_CSS: &str = r#"
:root {
  --bg:            #f6f7f9;
  --surface:       #ffffff;
  --surface-alt:   #f0f2f5;
  --border:        #e4e7eb;
  --text:          #14181f;
  --text-muted:    #6b7280;
  --income:        #16a34a;
  --income-soft:   #e9f7ef;
  --expense:       #dc2626;
  --expense-soft:  #fdecec;
  --accent:        #4f46e5;
  --accent-text:   #ffffff;
  --shadow:        0 1px 2px rgba(16, 24, 40, .05), 0 8px 24px rgba(16, 24, 40, .06);
  --radius:        14px;
  color-scheme:    light;
}

@media (prefers-color-scheme: dark) {
  :root {
    --bg:           #0e1116;
    --surface:      #161b22;
    --surface-alt:  #1c222b;
    --border:       #262c36;
    --text:         #e6edf3;
    --text-muted:   #9198a1;
    --income:       #3fb950;
    --income-soft:  #11291a;
    --expense:      #f85149;
    --expense-soft: #2c1618;
    --accent:       #6e73e8;
    --accent-text:  #ffffff;
    --shadow:       0 1px 2px rgba(0, 0, 0, .4), 0 8px 24px rgba(0, 0, 0, .3);
    color-scheme:   dark;
  }
}

* { box-sizing: border-box; }

body {
  margin: 0;
  background: var(--bg);
  color: var(--text);
  font-family: ui-sans-serif, system-ui, -apple-system, "Segoe UI", Roboto,
               "Helvetica Neue", Arial, "Noto Sans Thai", sans-serif;
  font-size: 15px;
  line-height: 1.5;
  -webkit-font-smoothing: antialiased;
}

.shell {
  max-width: 780px;
  margin: 0 auto;
  padding: 32px 20px 72px;
}

.shell--narrow {
  max-width: 400px;
  padding-top: 12vh;
}

/* --- Header ------------------------------------------------------------- */

.app-header {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  flex-wrap: wrap;
  gap: 12px;
  margin-bottom: 26px;
}

/* A flex item defaults to min-width:auto and refuses to shrink below its
   content, so a long username would push the nav off the row. */
.app-header__brand {
  min-width: 0;
}

.app-header__nav { display: flex; gap: 8px; flex-wrap: wrap; }

.app-title {
  margin: 0 0 2px;
  font-size: 25px;
  font-weight: 700;
  letter-spacing: -0.02em;
}

.app-subtitle {
  margin: 0;
  color: var(--text-muted);
  font-size: 13px;
  overflow-wrap: anywhere;
}

.view-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  margin-bottom: 16px;
}

.view-title { margin: 0; font-size: 18px; font-weight: 650; }

/* --- Buttons ------------------------------------------------------------ */

.btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 6px;
  border: 1px solid transparent;
  border-radius: 9px;
  padding: 8px 15px;
  font: inherit;
  font-size: 13.5px;
  font-weight: 600;
  line-height: 1.2;
  text-decoration: none;
  cursor: pointer;
  transition: filter .15s ease, background .15s ease;
}

.btn:disabled { opacity: .6; cursor: not-allowed; }

.btn--primary { background: var(--accent); color: var(--accent-text); }
.btn--primary:hover:not(:disabled) { filter: brightness(1.08); }

.btn--ghost {
  background: var(--surface);
  border-color: var(--border);
  color: var(--text);
}
.btn--ghost:hover { background: var(--surface-alt); }

.btn--block { width: 100%; margin-top: 4px; }

.btn--link {
  background: none;
  border: 0;
  color: var(--accent);
  font-size: 13px;
  font-weight: 550;
  padding: 12px 0 0;
  cursor: pointer;
  width: 100%;
}
.btn--link:hover { text-decoration: underline; }

.icon-btn {
  background: none;
  border: 0;
  color: var(--text-muted);
  font-size: 17px;
  line-height: 1;
  padding: 2px 5px;
  border-radius: 6px;
  cursor: pointer;
  opacity: 0;
  transition: opacity .15s ease, background .15s ease, color .15s ease;
}

.tx-row:hover .icon-btn,
.icon-btn:focus-visible { opacity: 1; }

.icon-btn:hover { background: var(--expense-soft); color: var(--expense); }

/* Touch devices have no hover, so the control must always be reachable. */
@media (hover: none) {
  .icon-btn { opacity: .65; }
}

/* --- Totals strip ------------------------------------------------------- */

.totals {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 12px;
  margin-bottom: 24px;
}

.total-tile {
  background: var(--surface);
  border: 1px solid var(--border);
  border-radius: var(--radius);
  box-shadow: var(--shadow);
  padding: 14px 16px;
}

.total-tile .label {
  display: block;
  font-size: 11px;
  font-weight: 600;
  letter-spacing: .07em;
  text-transform: uppercase;
  color: var(--text-muted);
  margin-bottom: 6px;
}

.total-tile .value {
  font-size: 19px;
  font-weight: 700;
  font-variant-numeric: tabular-nums;
  letter-spacing: -0.01em;
}

/* --- Daily summary cards ------------------------------------------------ */

.card-list { display: flex; flex-direction: column; gap: 14px; }

.day-card {
  background: var(--surface);
  border: 1px solid var(--border);
  border-radius: var(--radius);
  box-shadow: var(--shadow);
  padding: 18px 20px;
  transition: transform .16s ease, box-shadow .16s ease;
}

.day-card:hover {
  transform: translateY(-2px);
  box-shadow: 0 2px 4px rgba(16, 24, 40, .06), 0 14px 32px rgba(16, 24, 40, .10);
}

.day-card__head {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 12px;
  margin-bottom: 14px;
}

.day-card__date  { font-size: 15px; font-weight: 650; }
.day-card__count { font-size: 12px; color: var(--text-muted); white-space: nowrap; }

.day-card__figures {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 10px;
}

.figure { border-radius: 10px; padding: 10px 12px; background: var(--surface-alt); }

.figure .label {
  display: block;
  font-size: 10.5px;
  font-weight: 600;
  letter-spacing: .06em;
  text-transform: uppercase;
  color: var(--text-muted);
  margin-bottom: 3px;
}

.figure .value {
  font-size: 15.5px;
  font-weight: 700;
  font-variant-numeric: tabular-nums;
}

.figure--income  { background: var(--income-soft); }
.figure--expense { background: var(--expense-soft); }

/* --- Transaction rows --------------------------------------------------- */

.tx-list {
  margin-top: 14px;
  border-top: 1px dashed var(--border);
  padding-top: 8px;
  display: flex;
  flex-direction: column;
}

.tx-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  padding: 7px 2px;
  font-size: 13.5px;
  border-radius: 8px;
}

.tx-row:hover { background: var(--surface-alt); }

.tx-row__meta { min-width: 0; }

.tx-row__category {
  font-weight: 550;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

/* Sits beside the timestamp in .tx-row__sub; italics separate free text from
   the fixed-format time without adding another colour. */
.tx-row__note {
  font-style: italic;
}

.tx-row__sub {
  font-size: 12px;
  color: var(--text-muted);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.tx-row__actions { display: flex; align-items: center; gap: 4px; }

.tx-row__amount {
  font-variant-numeric: tabular-nums;
  font-weight: 600;
  white-space: nowrap;
}

/* --- Forms -------------------------------------------------------------- */

.form-card, .auth-card {
  background: var(--surface);
  border: 1px solid var(--border);
  border-radius: var(--radius);
  box-shadow: var(--shadow);
  padding: 22px;
}

.field { margin-bottom: 14px; }

.field__label {
  display: block;
  font-size: 12px;
  font-weight: 600;
  color: var(--text-muted);
  margin-bottom: 5px;
}

.input {
  width: 100%;
  background: var(--bg);
  border: 1px solid var(--border);
  border-radius: 9px;
  padding: 9px 12px;
  color: var(--text);
  font: inherit;
  font-size: 14.5px;
}

.input:focus-visible {
  outline: 2px solid var(--accent);
  outline-offset: 1px;
  border-color: transparent;
}

.field__error  { color: var(--expense); font-size: 13px; margin: 0 0 10px; }
.field__notice { color: var(--income);  font-size: 13px; margin: 0 0 10px; }

.segmented {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 6px;
  background: var(--bg);
  border: 1px solid var(--border);
  border-radius: 10px;
  padding: 4px;
}

.segmented__item {
  background: none;
  border: 0;
  border-radius: 7px;
  padding: 8px;
  font: inherit;
  font-size: 13.5px;
  font-weight: 600;
  color: var(--text-muted);
  cursor: pointer;
  transition: background .15s ease, color .15s ease;
}

.segmented__item.is-active[data-kind="income"]  { background: var(--income-soft);  color: var(--income); }
.segmented__item.is-active[data-kind="expense"] { background: var(--expense-soft); color: var(--expense); }

/* --- States ------------------------------------------------------------- */

.state-card {
  background: var(--surface);
  border: 1px solid var(--border);
  border-radius: var(--radius);
  box-shadow: var(--shadow);
  padding: 32px 24px;
  text-align: center;
}

.state-card__title { font-weight: 650; margin-bottom: 6px; }
.state-card__body  { color: var(--text-muted); font-size: 13.5px; overflow-wrap: anywhere; }

.state-card--error {
  border-color: var(--expense);
  background: var(--expense-soft);
  text-align: left;
  padding: 18px 20px;
  margin-bottom: 14px;
}

.setup-steps {
  text-align: left;
  margin: 14px 0 0;
  padding-left: 20px;
  color: var(--text-muted);
  font-size: 13.5px;
  line-height: 1.9;
}

code {
  background: var(--surface-alt);
  border: 1px solid var(--border);
  border-radius: 5px;
  padding: 1px 5px;
  font-size: 12.5px;
}

.spinner {
  width: 26px;
  height: 26px;
  margin: 0 auto 12px;
  border: 2.5px solid var(--border);
  border-top-color: var(--accent);
  border-radius: 50%;
  animation: spin .7s linear infinite;
}

@keyframes spin { to { transform: rotate(360deg); } }

/* --- Responsive --------------------------------------------------------- */

@media (max-width: 560px) {
  .shell  { padding: 24px 14px 56px; }
  .totals { grid-template-columns: 1fr; }
  .app-header { flex-direction: column; align-items: stretch; }
  .app-header__nav .btn { flex: 1; }
}

@media (prefers-reduced-motion: reduce) {
  .spinner { animation-duration: 2s; }
  .day-card, .btn, .icon-btn { transition: none; }
  .day-card:hover { transform: none; }
}
"#;

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::fs;
    use std::path::Path;

    /// Collect every class token used in a `class:` attribute across `src/`.
    fn classes_used_in_rsx(dir: &Path, found: &mut BTreeSet<String>) {
        for entry in fs::read_dir(dir).expect("src/ is readable") {
            let path = entry.expect("readable entry").path();

            if path.is_dir() {
                classes_used_in_rsx(&path, found);
                continue;
            }
            if path.extension().is_none_or(|ext| ext != "rs") {
                continue;
            }
            // Skip this file: the scanner's own source contains `class:` inside
            // string literals, which it would then report against itself.
            if path.file_name().is_some_and(|name| name == "theme.rs") {
                continue;
            }

            let source = fs::read_to_string(&path).expect("source file is UTF-8");

            for line in source.lines() {
                let Some((_, rest)) = line.split_once("class:") else {
                    continue;
                };

                // Take only this attribute's value — up to the comma that ends
                // it. A naive "every literal on the line" scan would also pick
                // up sibling text content, as in
                // `h2 { class: "view-title", "New transaction" }`.
                //
                // Commas inside strings or nested delimiters do not terminate
                // it, which is what makes the conditional form work:
                // `class: if c { "a" } else { "b" },`
                let mut value = String::new();
                let mut depth = 0usize;
                let mut in_string = false;

                for ch in rest.chars() {
                    match ch {
                        '"' => in_string = !in_string,
                        _ if in_string => {}
                        '{' | '(' => depth += 1,
                        '}' | ')' => depth = depth.saturating_sub(1),
                        ',' if depth == 0 => break,
                        _ => {}
                    }
                    value.push(ch);
                }

                for literal in value.split('"').skip(1).step_by(2) {
                    found.extend(literal.split_whitespace().map(str::to_string));
                }
            }
        }
    }

    /// A misspelled class name compiles, passes every other test, and then
    /// renders unstyled — the failure is invisible to the toolchain and only
    /// shows up in a browser. This closes that gap.
    #[test]
    fn every_class_used_in_rsx_is_defined_in_global_css() {
        let mut used = BTreeSet::new();
        classes_used_in_rsx(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("src").as_path(),
            &mut used,
        );

        assert!(
            !used.is_empty(),
            "found no `class:` attributes — the scanner is broken, not the styles"
        );

        let undefined: Vec<&String> = used
            .iter()
            .filter(|class| !super::GLOBAL_CSS.contains(&format!(".{class}")))
            .collect();

        assert!(
            undefined.is_empty(),
            "these classes are used in rsx! but not defined in GLOBAL_CSS: {undefined:?}"
        );
    }
}
