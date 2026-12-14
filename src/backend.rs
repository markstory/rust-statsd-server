use crate::backends::console;
use crate::backends::file;
use crate::backends::graphite;
use crate::buckets::Buckets;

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
pub fn factory(
    console: &bool,
    graphite: &bool,
    file: &bool,
    graphite_host: &str,
    graphite_port: &u16,
    file_path: &str,
) -> Box<[Box<dyn Backend>]> {
    let mut backends: Vec<Box<dyn Backend>> = Vec::with_capacity(3);
    if *console {
        backends.push(Box::new(console::Console::new()));
    }
    if *graphite {
        backends.push(Box::new(graphite::Graphite::new(
            graphite_host,
            *graphite_port,
        )));
    }
    if *file {
        backends.push(Box::new(file::File::new(file_path.to_owned())));
    }
    backends.into_boxed_slice()
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn factory_makes_graphite() {
        let backends = factory(&false, &true, &false, "127.0.0.1", &2300, "");
        assert_eq!(1, backends.len());
    }

    #[test]
    fn factory_makes_console() {
        let backends = factory(&true, &false, &false, "127.0.0.1", &2300, "");
        assert_eq!(1, backends.len());
    }

    #[test]
    fn factory_makes_file() {
        let backends = factory(&false, &false, &true, "127.0.0.1", &2300, "/tmp/stats.log");
        assert_eq!(1, backends.len());
    }

    #[test]
    fn factory_makes_multiple() {
        let backends = factory(&true, &true, &false, "127.0.0.1", &2300, "");
        assert_eq!(2, backends.len());
    }
}
