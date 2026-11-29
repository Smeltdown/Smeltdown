pub mod belts;
pub mod miner;

use belts::BeltConfig;
use miner::MinerConfig;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Building {
    Miner(MinerConfig),
    Belt(BeltConfig),
    // später Assambler() ...
}
