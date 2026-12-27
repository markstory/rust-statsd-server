use crate::backend::Backend;
use crate::buckets::Buckets;
use rusqlite::{Connection, params};
use time;

#[derive(Debug)]
pub struct Sqlite {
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
    pub fn new(file_path: String) -> Sqlite {
        Sqlite {
            connection: None,
            file_path,
        }
    }
}

impl Sqlite {
    fn get_connection(&mut self) -> &Connection {
        if self.connection.is_some() {
            return self.connection.as_ref().unwrap();
        }

        let res = Connection::open(self.file_path.clone());
        if let Err(err) = res {
            panic!("Failed to create sqlite connection {:?}", err);
        }
        let mut conn = res.unwrap();
        create_schema(&mut conn);
        self.connection = Some(conn);

        self.connection.as_ref().unwrap()
    }
}

fn create_schema(connection: &mut Connection) {
    let table_exists = connection.table_exists(None, "statsd_metrics");
    let create_table = match table_exists {
        // Table exists.
        Ok(exists) => !exists,
        Err(err) => {
            panic!(
                "Failed to check if the statsd_metrics table exists {:?}",
                err
            );
        }
    };
    if create_table {
        let create_table_res = connection.execute(
            "CREATE TABLE statsd_metrics (
                bucket_timestamp INTEGER NOT NULL,
                metric_name TEXT NOT NULL,
                metric_kind TEXT NOT NULL,
                value REAL NOT null,
                PRIMARY KEY (bucket_timestamp, metric_name, metric_kind)
            ) STRICT;
            ",
            [],
        );
        match create_table_res {
            Ok(_updated) => println!("Initialized schema for sqlite"),
            Err(err) => {
                println!("ERROR: Could not initialize schema for sqlite {:?}", err);
                panic!("Could not create schema for sqlite storage");
            }
        }
    }
}

impl Backend for Sqlite {
    fn flush_buckets(&mut self, buckets: &Buckets) {
        let connection = self.get_connection();

        let now = time::get_time().sec;
        let mut buffer: Vec<(&i64, &String, &str, &f64)> = Vec::new();
        for (key, value) in buckets.counters().iter() {
            buffer.push((&now, key, "c", value));
        }
        for (key, value) in buckets.gauges().iter() {
            buffer.push((&now, key, "g", value));
        }
        for (key, value) in buckets.timer_data().iter() {
            buffer.push((&now, key, "ms", value));
        }
        let batch_size = 50;
        let rows = buffer.len();
        let batches = (rows / batch_size) + 1;
        let offset = 0;

        // TODO implement batching & transactions
        for _ in 0..batches {
            let start = offset;
            if buffer.get(start).is_none() {
                break;
            }
            let end = if buffer.get(offset + batch_size).is_some() {
                offset + batch_size
            } else {
                buffer.len()
            };

            // TODO handle conflicts with upsert.
            let query = String::from(
                "INSERT INTO 
                statsd_metrics (bucket_timestamp, metric_name, metric_kind, value)
                VALUES (?1, ?2, ?3, ?4)",
            );
            let mut stmt = connection
                .prepare(&query)
                .expect("Could not create a statement");

            // TODO insert in small batches (32 param max)
            for row in &mut buffer[start..end] {
                stmt.execute(params![row.0, row.1, row.2, row.3])
                    .expect("Failed to insert");
            }
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::buckets::Buckets;
    use crate::metric::{Metric, MetricKind};
    use crate::metric_processor::process;
    use rusqlite::fallible_streaming_iterator::FallibleStreamingIterator;

    fn make_buckets() -> Buckets {
        let mut buckets = Buckets::new();
        let m1 = Metric::new("test.counter", 1.0, MetricKind::Counter(1.0));
        let m2 = Metric::new("test.gauge", 3.211, MetricKind::Gauge);

        let m3 = Metric::new("test.timer", 12.101, MetricKind::Timer);
        let m4 = Metric::new("test.timer", 1.101, MetricKind::Timer);
        let m5 = Metric::new("test.timer", 3.101, MetricKind::Timer);
        buckets.add(&m1);
        buckets.add(&m2);
        buckets.add(&m3);
        buckets.add(&m4);
        buckets.add(&m5);
        process(&mut buckets);
        buckets
    }

    fn database_path() -> String {
        let timestamp = time::get_time();
        format!("/tmp/rust-statsd-server-metrics-{}", timestamp.sec)
    }

    #[test]
    fn test_format_buckets_no_timers() {
        let path = database_path();
        let buckets = make_buckets();
        let mut sqlite = Sqlite::new(path.clone());
        sqlite.flush_buckets(&buckets);

        let connection = Connection::open(path).expect("failed to open db");
        let mut stmt = connection
            .prepare("SELECT * FROM statsd_metrics WHERE metric_name = ?1")
            .expect("Could not create a statement");
        let rows = stmt.query(["test.counter"]).expect("Failed to run query");
        assert_eq!(1, rows.count().unwrap());

        let rows = stmt.query(["test.gauge"]).expect("Failed to run query");
        assert_eq!(1, rows.count().unwrap());

        let rows = stmt.query(["test.timer.max"]).expect("Failed to run query");
        assert_eq!(1, rows.count().unwrap());

        let rows = stmt
            .query(["test.timer.mean"])
            .expect("Failed to run query");
        assert_eq!(1, rows.count().unwrap());
    }
}
