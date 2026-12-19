use crate::backend::Backend;
use crate::buckets::Buckets;
use std::fs;
use std::io::Write;
use time;

#[derive(Debug)]
pub struct File {
    file_path: String,
}

impl File {
    /// Create a Console formatter that saves metrics to a simple file
    ///
    /// # Examples
    ///
    /// ```
    /// let file = File::new("/tmp/statsd.log");
    /// ```
    ///
    /// Values are stored as <timestamp>,<metric-name>,<kind>,<value>
    pub fn new(file_path: String) -> File {
        File { file_path }
    }
}

/// Print a single stats line.
fn fmt_line(now: &time::Timespec, key: &str, kind: &str, value: &f64) -> String {
    format!("{:?},{},{},{}", now, key, kind, value)
}

impl Backend for File {
    fn flush_buckets(&mut self, buckets: &Buckets) {
        let now = time::get_time();
        let mut buffer = Vec::new();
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
        if let Ok(mut fp) = file_res {
            let write_res = fp.write(buffer.join("\n").as_bytes());
            if let Err(err) = write_res {
                let path = &self.file_path;
                println!("Could not flush metrics to {path}: {err:?}");
            }
        } else {
            let path = &self.file_path;
            println!("Could not flush metrics to {path}");
        }
    }
}
