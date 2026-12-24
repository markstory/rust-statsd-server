use crate::backend::Backend;
use crate::buckets::Buckets;
use rusqlite::{Connection, Result};
use time;

#[derive(Debug)]
pub struct File {
    connection: Option<Connection>,
    file_path: String,
}

impl Sqlite {
    /// Create a storage backend that writes to a sqlite databse.
    ///
    /// # Example
    ///
    /// ```
    /// let sqlite = Sqlite::new("/tmp/metrics.sqlite");
    /// ```
    /// Metrics will be saved into the `statsd_metrics` table. 
    /// If the file path provided does not exist, it will be created,
    /// and the `statsd_metrics` table will be created if required.
    pub fn new(file_path: String) -> File {
        Sqlite { connection: None, file_path}
    }
}

impl Sqlite {
    fn get_connection(&mut self) -> Connection {
    }

    fn create_schema(&mut self) {
    }
}

impl Backend for Sqlite {
    fn flush_buckets(&mut self, buckets: &Buckets) {
        let now = time::get_time();
        let mut buffer = Vec::new();
        /*
        for (key, value) in buckets.counters().iter() {
            buffer.push(fmt_line(&now, key, "c", value));
        }
        for (key, value) in buckets.gauges().iter() {
            buffer.push(fmt_line(&now, key, "g", value));
        }
        for (key, value) in buckets.timer_data().iter() {
            buffer.push(fmt_line(&now, key, "ms", value));
        }

        let file_res = match fs::exists(&self.file_path) {
            Ok(true) => fs::File::options().append(true).open(&self.file_path),
            Ok(false) => fs::File::create(&self.file_path),
            Err(_) => fs::File::create(&self.file_path),
        };
        */
    }
}
