use common::protocol::chunkserver_master::ChunkServerMessage;
use common::threadpool::ThreadPool;
use std::io::BufReader;
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc};
use std::sync::mpsc::Sender;
use std::thread;
use std::thread::JoinHandle;
use crate::state::Mutation;


pub struct DataServer {
    address: SocketAddr,
    running: Arc<AtomicBool>,
    handler: Option<JoinHandle<()>>,
}

impl DataServer {
    pub fn new(address: SocketAddr) -> Self {
        DataServer {
            address,
            running: Arc::new(AtomicBool::new(false)),
            handler: None,
        }
    }

    pub fn start(&mut self, tx: Sender<Mutation>) {
        let address = self.address;
        let running = Arc::clone(&self.running);
        running.store(true, Ordering::SeqCst);
        let handler = thread::spawn(move || {
            println!("Starting server on port {}", address.port());
            let listener = TcpListener::bind(address).unwrap();
            let pool = ThreadPool::new(2);
            for stream in listener.incoming() {
                if !running.load(Ordering::SeqCst) {
                    break;
                }
                let stream = stream.unwrap();
                let tx = tx.clone();
                pool.execute(move || {
                    Self::handle_connection(stream,tx);
                });
            }
        });
        self.handler.replace(handler);
    }

    fn handle_connection(incoming_stream: TcpStream, tx: Sender<Mutation>) {
        let chunkserver_address = incoming_stream.peer_addr().unwrap();
        println!("New connection from: {}", chunkserver_address);
        let mut buf_reader = BufReader::new(incoming_stream);
        while let Ok(response) = common::receive_frame(&mut buf_reader) {
            match response {
                ChunkServerMessage::HeartBeat(_msg) => {
                    if let Ok(_) = tx.send(Mutation::ChunkserverJoin(chunkserver_address)) {
                    }
                }
                ChunkServerMessage::CheckPoint(msg) => {
                    println!("Received checkpoint: {:?}", msg);
                }
            }
        }
    }
}

impl Drop for DataServer {
    fn drop(&mut self) {
        println!("Stopping DataServer...");
        self.running.store(false, Ordering::SeqCst);
        let _ = TcpStream::connect(self.address);
        if let Some(handler) = self.handler.take() {
            let _ = handler.join();
        }
    }
}
