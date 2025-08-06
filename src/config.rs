// use std::cell::Cell;

// pub struct Context {
//     pub config: Config,
//     had_error: Cell<bool>,
// }

// impl Default for Context {
//     fn default() -> Self {
//         Context {
//             config: Config::default(),
//             had_error: Cell::new(false),
//         }
//     }
// }

// impl Context {
//     pub fn set_error(&self) {
//         self.had_error.set(true);
//     }

//     pub fn unset_error(&self) {
//         self.had_error.set(false);
//     }

//     pub fn had_error(&self) -> bool {
//         self.had_error.get()
//     }

//     pub fn report_error(&self, line_number: usize, at: &str, message: &str) {
//         println!("{}", self.fmt_error(line_number, at, message));
//         self.set_error();
//     }

//     pub fn fmt_error(&self, line_number: usize, at: &str, message: &str) -> String {
//         format!(
//             "[line {}] Error{}{}: {}",
//             line_number,
//             if at.is_empty() { "" } else { " " },
//             at,
//             message
//         )
//     }
// }

pub struct Config {
    pub shotgun_scan_errors: bool,
    pub repeated_comparisons_as_syntax_error: bool,
    pub stop_after_scan_error: bool,
}

impl Default for Config {
    fn default() -> Config {
        Config {
            shotgun_scan_errors: true,
            repeated_comparisons_as_syntax_error: false,
            stop_after_scan_error: false,
        }
    }
}
