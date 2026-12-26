use crate::backends::console;
use crate::backends::file;
use crate::backends::graphite;
#[cfg(feature = "sqlite")]
use crate::backends::sqlite;
use crate::buckets::Buckets;
use crate::cli::Args;

/// Defines the interface that backends use to publish
/// metrics to their storage system.
pub trait Backend {
    /// This method should flush the current data to the backend.
    ///
    /// Called on server `flush` events, which occur on a timer
    /// (every 10 seconds by default).
    fn flush_buckets(&mut self, buckets: &Buckets) -> ();
}

/// Creates the collection of backends based on the paraemeters
///
pub fn factory(args: &Args) -> Box<[Box<dyn Backend>]> {
    let mut backends: Vec<Box<dyn Backend>> = Vec::with_capacity(3);
    if args.flag_console {
        backends.push(Box::new(console::Console::new()));
    }
    if args.flag_graphite {
        backends.push(Box::new(graphite::Graphite::new(
            &args.flag_graphite_host,
            args.flag_graphite_port,
        )));
    }
    if args.flag_file {
        backends.push(Box::new(file::File::new(args.flag_file_path.to_owned())));
    }
    if args.flag_sqlite {
        #[cfg(feature = "sqlite")]
        backends.push(Box::new(sqlite::Sqlite::new(
            args.flag_sqlite_path.to_owned(),
        )));

        #[cfg(not(feature = "sqlite"))]
        println!(
            "Cannot use SQLite backend as application was not compiled with --features=sqlite"
        );
    }
    backends.into_boxed_slice()
}

#[cfg(test)]
mod test {
    use super::*;
    fn make_args() -> Args {
        Args {
            flag_port: 8125,
            flag_flush_interval: 1,
            flag_console: false,
            flag_graphite: true,
            flag_file: false,
            flag_sqlite: false,
            flag_graphite_port: 2300,
            flag_graphite_host: "127.0.0.1".to_owned(),
            flag_file_path: "".to_owned(),
            flag_sqlite_path: "".to_owned(),
            flag_admin_host: "".to_owned(),
            flag_admin_port: 0,
        }
    }

    #[test]
    fn factory_makes_graphite() {
        let args = make_args();
        let backends = factory(&args);
        assert_eq!(1, backends.len());
    }

    #[test]
    fn factory_makes_console() {
        let mut args = make_args();
        args.flag_graphite = false;
        args.flag_console = true;
        let backends = factory(&args);
        assert_eq!(1, backends.len());
    }

    #[test]
    fn factory_makes_file() {
        let mut args = make_args();
        args.flag_graphite = false;
        args.flag_file = true;
        args.flag_file_path = "/tmp/stats.log".to_owned();

        let backends = factory(&args);
        assert_eq!(1, backends.len());
    }

    #[test]
    fn factory_makes_multiple() {
        let mut args = make_args();
        args.flag_console = true;

        let backends = factory(&args);
        assert_eq!(2, backends.len());
    }
}
