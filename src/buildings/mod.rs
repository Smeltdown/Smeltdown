pub mod belt;
pub mod miner;

use belt::BeltConfig;
use miner::MinerConfig;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Building {
    Miner(MinerConfig),
    Belt(BeltConfig),
    // später Assembler() ...
}
