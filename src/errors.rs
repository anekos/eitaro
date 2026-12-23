
use thiserror::Error;

use crate::types::DictionaryFormat;



pub type AppResult<T> = Result<T, AppError>;
pub type AppResultU = AppResult<()>;



#[derive(Error, Debug)]
pub enum AppError {
    #[error("Could not get application directory: {}", .0)]
    AppDirs(app_dirs::AppDirsError),
    #[error("CSV Error: {}", .0)]
    Csv(csv::Error),
    #[error("Deserialization error: {}", .0)]
    Deserialization(serde_json::Error),
    #[error("Dictionary format ({:?}) error: {}", .0, .1)]
    DictionaryFormat(DictionaryFormat, &'static str),
    #[error("Diesel error: {}", .0)]
    Diesel(diesel::result::Error),
    #[error("Connection error: {}", .0)]
    DieselConnection(diesel::result::ConnectionError),
    #[error("Error: {}", .0)]
    Eitaro(&'static str),
    #[error("Invalid number: {}", .0)]
    FloatingNumberFormat(std::num::ParseFloatError),
    #[error("Format error: {}", .0)]
    Format(std::fmt::Error),
    #[error("IO error: {}", .0)]
    Io(std::io::Error),
    #[error("Invalid number: {}", .0)]
    NumberFormat(std::num::ParseIntError),
    #[error("Not found")]
    NotFound,
    #[error("Parser error: {}", .0)]
    Pom(pom::Error),
    #[error("Readline error: {}", .0)]
    Readline(rustyline::error::ReadlineError),
    #[error("Regular expression error: {}", .0)]
    Regex(regex::Error),
    #[error("Error: {}", .0)]
    Standard(String),
    #[error("Unexpect error: {}", .0)]
    Unexpect(&'static str),
    #[error("UTF8 conversion error: {}", .0)]
    Utf8(std::str::Utf8Error),
    #[error("Void")]
    Void,
}


macro_rules! define_error {
    ($source:ty, $kind:ident) => {
        impl From<$source> for AppError {
            fn from(error: $source) -> AppError {
                AppError::$kind(error)
            }
        }
    }
}


define_error!(app_dirs::AppDirsError, AppDirs);
define_error!(csv::Error, Csv);
define_error!(serde_json::Error, Deserialization);
define_error!(diesel::result::ConnectionError, DieselConnection);
define_error!(diesel::result::Error, Diesel);
define_error!(pom::Error, Pom);
define_error!(regex::Error, Regex);
define_error!(rustyline::error::ReadlineError, Readline);
define_error!(std::fmt::Error, Format);
define_error!(std::num::ParseFloatError, FloatingNumberFormat);
define_error!(std::num::ParseIntError, NumberFormat);
define_error!(std::str::Utf8Error, Utf8);




impl From<Box<dyn std::error::Error>> for AppError {
    fn from(error: Box<dyn std::error::Error>) -> AppError {
        AppError::Standard(error.to_string())
    }
}

impl From<std::io::Error> for AppError {
    fn from(error: std::io::Error) -> AppError {
        if error.kind() == std::io::ErrorKind::BrokenPipe {
            AppError::Void
        } else {
            AppError::Io(error)
        }
    }
}
