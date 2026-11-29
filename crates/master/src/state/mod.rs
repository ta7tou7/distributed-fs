use std::collections::HashSet;
use std::net::SocketAddr;

pub struct MasterState {
    chunkservers: HashSet<SocketAddr>,
}

impl MasterState {
    pub fn init() -> MasterState {
        MasterState {
            chunkservers: HashSet::new(),
        }
    }
}

pub enum Mutation {
    ChunkserverJoin(SocketAddr),
}


impl Mutation {
    pub fn mutate(self, state: &mut MasterState) -> bool {
        match self {
            Mutation::ChunkserverJoin(addr) => {
                if state.chunkservers.insert(addr) {
                    println!("{} joined chunkservers", addr);
                }
            }
        }
        true
    }
}