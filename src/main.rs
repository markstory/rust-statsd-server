use std::str;
use std::sync::mpsc::channel;
use std::thread;

// Local module imports.
mod backend;
mod buckets;
mod cli;
mod management;
mod metric;
mod metric_processor;
mod server;
mod backends {
    pub mod console;
    pub mod file;
    pub mod graphite;

    #[cfg(feature = "sqlite")]
    pub mod sqlite;
}

fn main() {
    let args = cli::parse_args();

    let mut backends = backend::factory(&args);

    let (event_send, event_recv) = channel();
    let flush_send = event_send.clone();
    let udp_send = event_send.clone();
    let tcp_send = event_send.clone();

    let mut buckets = buckets::Buckets::new();

    println!(
        "Starting statsd - {}",
        time::at(buckets.start_time()).rfc822()
    );
    println!("Data server on 0.0.0.0:{}", args.flag_port);
    println!(
        "Admin server on {}:{}",
        args.flag_admin_host, args.flag_admin_port
    );

    // Setup the UDP server which publishes events to the event channel
    let port = args.flag_port;
    thread::spawn(move || {
        server::udp_server(udp_send, port);
    });

    // Setup the TCP server for administration
    let tcp_port = args.flag_admin_port;
    let tcp_host = args.flag_admin_host;
    thread::spawn(move || {
        server::admin_server(tcp_send, tcp_port, &tcp_host);
    });

    // Run the timer that flushes metrics to the backends.
    let flush_interval = args.flag_flush_interval;
    thread::spawn(move || {
        server::flush_timer_loop(flush_send, flush_interval);
    });

    // Main event loop.
    loop {
        let result = match event_recv.recv() {
            Ok(res) => res,
            Err(e) => panic!("Event channel has hung up: {:?}", e),
        };

        match result {
            server::Event::TimerFlush => {
                buckets.process();
                for backend in backends.iter_mut() {
                    backend.flush_buckets(&buckets);
                }
                buckets.reset();
            }

            server::Event::UdpMessage(buf) => {
                // Create the metric and push it into the buckets.
                let _ = str::from_utf8(&buf)
                    .map(|val| {
                        // TODO figure out what to do when packets contain partial metric lines.
                        // From a test with an application, the other half of the metric line was
                        // never sent.
                        metric::Metric::parse(val)
                            .map(|metrics| {
                                for metric in metrics.iter() {
                                    buckets.add(metric);
                                }
                            })
                            .map_err(|err| {
                                println!("Invalid metric: {}", err);
                                buckets.add_bad_message();
                            })
                    })
                    .map_err(|err| {
                        // non-utf8 data is also a bad message.
                        println!("recieved bad data: {}", err);
                        buckets.add_bad_message();
                    });
            }

            server::Event::TcpMessage(stream) => {
                management::exec(stream, &mut buckets);
            }
        }
    }
}
