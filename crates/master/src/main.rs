use crate::data_server::DataServer;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use crate::state::{MasterState, Mutation};

pub mod data_server;
mod server;
pub mod state;

fn main() {
    let (tx, rx) = std::sync::mpsc::channel::<Mutation>();
    // port listening to messages from client
    let server = server::start_server(12000);
    // port listening to messages from chunkserver
    let mut data_server = DataServer::new(SocketAddr::new(
        IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)),
        12001,
    ));
    data_server.start(tx.clone());
    let mut master_state = MasterState::init();
    while let Ok(mutation) = rx.recv() {
        mutation.mutate(&mut master_state);
    }
    server.join().unwrap();
}
