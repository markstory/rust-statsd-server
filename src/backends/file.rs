use std::fs;
use std::io::Write;
use crate::backend::Backend;
use crate::buckets::Buckets;
use time;

#[derive(Debug)]
pub struct File {
    file_path: String,
}


impl File {
    /// Create a Console formatter that prints to stdout
    ///
    /// # Examples
    ///
    /// ```
    /// let file = File::new("/tmp/statsd.log");
    /// ```
    pub fn new(file_path: String) -> File {
        File { file_path }
    }
}

/// Print a single stats line.
fn fmt_line(now: &time::Timespec, key: &str, value: &f64) -> String {
    format!("{:?},{},{}", now, key, value)
}


impl Backend for File {
    fn flush_buckets(&mut self, buckets: &Buckets) {
        let now = time::get_time();
        let mut buffer = Vec::new();
        for (key, value) in buckets.counters().iter() {
            buffer.push(fmt_line(&now, key, value));
        }
        for (key, value) in buckets.gauges().iter() {
            buffer.push(fmt_line(&now, key, value));
        }
        for (key, value) in buckets.timer_data().iter() {
            buffer.push(fmt_line(&now, key, value));
        }
        let res = fs::File::open(self.file_path.clone());
        if let Ok(mut fp) = res {
            // TODO handle errors/log failures.
            let _ = fp.write(buffer.join("\n").as_bytes());
        }
    }
}
