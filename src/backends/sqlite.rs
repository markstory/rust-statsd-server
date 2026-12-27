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
                println!("save row {:?}", row);
                stmt.execute(params![row.0, row.1, row.2, row.3])
                    .expect("Failed to insert");
            }
        }
    }
}
