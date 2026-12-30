use crate::buckets::Buckets;
use crate::metric::{Metric, MetricKind};
use std::collections::HashMap;

/// Creates derived values from metric data.
///
/// Creates:
///
/// - timer percentile data.
/// - internal processing metrics
pub fn process(buckets: &mut Buckets) {
    let start_time = time::get_time();

    let mut timer_data = HashMap::new();

    // Add the various derived values for timers.
    for (key, values) in buckets.timers().iter() {
        let mut v = values.clone();
        v.sort_by(|a, b| a.partial_cmp(b).unwrap());

        let len = v.len() as f64;
        let sum = v.iter().fold(0.0, |sum, x| sum + x);
        let mean = if len > 0.0 { sum / len } else { 0.0 };

        // Get population standard deviation
        let sum_diff = v.iter().fold(0.0, |sum, x| sum + (x - mean).powi(2));
        let stddev = if len > 0.0 {
            (sum_diff / len).sqrt()
        } else {
            0.0
        };

        let median = percentile(&v, 0.5);
        let upper_95 = percentile(&v, 0.95);

        timer_data.insert(format!("{}.min", key), *v.first().unwrap_or(&0.0));
        timer_data.insert(format!("{}.max", key), *v.last().unwrap_or(&0.0));
        timer_data.insert(format!("{}.count", key), len);
        timer_data.insert(format!("{}.mean", key), mean);
        timer_data.insert(format!("{}.median", key), median);
        timer_data.insert(format!("{}.stddev", key), stddev);
        timer_data.insert(format!("{}.upper_95", key), upper_95);
    }
    buckets.set_timer_data(timer_data);

    let duration = time::get_time() - start_time;
    let process_duration = Metric::new(
        "statsd.processing_time",
        duration.num_milliseconds() as f64,
        MetricKind::Counter(1.0),
    );
    buckets.add(&process_duration);
}

/// Extract the value at the given percentile.
/// If vector has an even length, two values will be
/// averaged together.
fn percentile(values: &[f64], tile: f64) -> f64 {
    let len = values.len();
    let index = (len as f64 * tile) as usize;
    if len.is_multiple_of(2) && values.get(index).is_some() {
        (values[index - 1] + values[index]) / 2.0
    } else if values.get(index).is_some() {
        values[index]
    } else {
        0.0
    }
}

#[cfg(test)]
mod test {
    use super::super::buckets::Buckets;
    use super::super::metric::{Metric, MetricKind};
    use super::*;

    fn make_buckets() -> Buckets {
        let mut buckets = Buckets::new();

        let metrics = [
            Metric::new("some.timer", 13.1, MetricKind::Timer),
            Metric::new("some.timer", 33.7, MetricKind::Timer),
            Metric::new("some.timer", 3.4, MetricKind::Timer),
            Metric::new("some.timer", 12.1, MetricKind::Timer),
        ];
        for m in metrics.iter() {
            buckets.add(m);
        }
        buckets
    }

    fn assert_float(expected: &str, value: &f64) {
        assert_eq!(expected, format!("{:.*}", 3, value));
    }

    #[test]
    fn test_process_timer_data() {
        let mut buckets = make_buckets();
        process(&mut buckets);

        assert_eq!(Some(&3.4), buckets.timer_data().get("some.timer.min"));
        assert_eq!(Some(&33.7), buckets.timer_data().get("some.timer.max"));
        assert_eq!(Some(&4.0), buckets.timer_data().get("some.timer.count"));
        assert_float(
            "15.575",
            buckets.timer_data().get("some.timer.mean").unwrap(),
        );
        assert_float(
            "12.600",
            buckets.timer_data().get("some.timer.median").unwrap(),
        );
        assert_float(
            "11.124",
            buckets.timer_data().get("some.timer.stddev").unwrap(),
        );
        assert_float(
            "23.400",
            buckets.timer_data().get("some.timer.upper_95").unwrap(),
        );
    }

    #[test]
    fn test_process_timer_data_empty_timer() {
        let mut buckets = Buckets::new();
        buckets.add(&Metric::new("view.duration", 13.1, MetricKind::Timer));

        process(&mut buckets);
        assert_float(
            "13.100",
            buckets.timer_data().get("view.duration.mean").unwrap(),
        );

        // Reset the buckets and collect aggregates with no values.
        buckets.reset();
        process(&mut buckets);
        assert_float(
            "0.000",
            buckets.timer_data().get("view.duration.mean").unwrap(),
        );
        assert_float(
            "0.000",
            buckets.timer_data().get("view.duration.min").unwrap(),
        );
        assert_float(
            "0.000",
            buckets.timer_data().get("view.duration.max").unwrap(),
        );
    }

    #[test]
    fn test_set_internal_metrics() {
        let mut buckets = make_buckets();

        process(&mut buckets);
        assert_eq!(Some(&0.0), buckets.counters().get("statsd.processing_time"));
    }
}
