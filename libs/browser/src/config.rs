#[derive(Clone, Debug)]
pub struct Config {
    pub driver_path: String,
    pub pid_folder_path: String,
}

impl Config {
    pub fn from_env() -> Self {
        Self {
            driver_path: std::env::var("BROWSER_DRIVER_PATH").unwrap(),
            pid_folder_path: std::env::var("BROWSER_PID_FOLDER_PATH").unwrap(),
        }
    }
}
