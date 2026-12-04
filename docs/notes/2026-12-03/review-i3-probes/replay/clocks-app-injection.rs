fn f(rx: &Receiver<()>) { rx.recv_timeout(Duration::from_secs(3)).unwrap(); } // NEW outside scanner
