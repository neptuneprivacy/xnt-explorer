use neptune_privacy::api::export::BlockHeight;
use neptune_privacy::api::export::NativeCurrencyAmount;
use neptune_privacy::protocol::consensus::block::block_height::BLOCKS_PER_GENERATION;
use neptune_privacy::protocol::consensus::block::Block;
use neptune_privacy::protocol::consensus::block::PREMINE_MAX_SIZE;

/// Return the pair (liquid supply, total supply)
///
/// Assumes all redemption claims have been rewarded.
pub(crate) fn monetary_supplies(
    block_height: BlockHeight,
) -> (NativeCurrencyAmount, NativeCurrencyAmount) {
    let block_height: u64 = block_height.into();
    let (num_generations, num_blocks_in_curr_gen): (u64, u32) = (
        block_height / BLOCKS_PER_GENERATION,
        (block_height % BLOCKS_PER_GENERATION)
            .try_into()
            .expect("There are fewer than u32::MAX blocks per generation"),
    );

    let mut total_supply = PREMINE_MAX_SIZE;
    let blocks_per_generation: u32 = BLOCKS_PER_GENERATION
        .try_into()
        .expect("There are fewer than u32::MAX blocks per generation");

    for gen in 0..num_generations {
        let gen_subsidy =
            Block::block_subsidy(BlockHeight::from(gen * BLOCKS_PER_GENERATION));
        total_supply += gen_subsidy.scalar_mul(blocks_per_generation);
    }

    let curr_gen_subsidy =
        Block::block_subsidy(BlockHeight::from(num_generations * BLOCKS_PER_GENERATION));
    total_supply += curr_gen_subsidy.scalar_mul(num_blocks_in_curr_gen);

    let liquid_supply = total_supply;

    (liquid_supply, total_supply)
}

#[cfg(test)]
mod tests {
    use neptune_privacy::protocol::consensus::block::block_height::BLOCKS_PER_GENERATION;
    use neptune_privacy::protocol::consensus::block::Block;
    use neptune_privacy::protocol::consensus::block::PREMINE_MAX_SIZE;

    use super::*;

    #[test]
    fn at_genesis_supply_equals_premine() {
        let (liquid, total) = monetary_supplies(BlockHeight::genesis());
        assert_eq!(PREMINE_MAX_SIZE, liquid);
        assert_eq!(PREMINE_MAX_SIZE, total);
    }

    #[test]
    fn liquid_always_equals_total() {
        for height in [0u64, 1, 100, BLOCKS_PER_GENERATION - 1, BLOCKS_PER_GENERATION, BLOCKS_PER_GENERATION * 5 + 7] {
            let (liquid, total) = monetary_supplies(BlockHeight::from(height));
            assert_eq!(liquid, total, "liquid != total at height {height}");
        }
    }

    #[test]
    fn supply_grows_with_height() {
        let (s0, _) = monetary_supplies(BlockHeight::from(0u64));
        let (s1, _) = monetary_supplies(BlockHeight::from(1u64));
        let (s2, _) = monetary_supplies(BlockHeight::from(BLOCKS_PER_GENERATION));
        let (s3, _) = monetary_supplies(BlockHeight::from(BLOCKS_PER_GENERATION * 2));
        assert!(s1 > s0);
        assert!(s2 > s1);
        assert!(s3 > s2);
    }

    #[test]
    fn one_block_mined_adds_gen0_subsidy() {
        let gen0_subsidy = Block::block_subsidy(BlockHeight::from(0u64));
        let (supply, _) = monetary_supplies(BlockHeight::from(1u64));
        assert_eq!(PREMINE_MAX_SIZE + gen0_subsidy, supply);
    }

    #[test]
    fn generation_boundary_uses_correct_subsidy() {
        // At height BLOCKS_PER_GENERATION, gen 0 is complete and gen 1 has 0 blocks.
        let gen0_subsidy = Block::block_subsidy(BlockHeight::from(0u64));
        let gen1_subsidy = Block::block_subsidy(BlockHeight::from(BLOCKS_PER_GENERATION));
        assert!(gen1_subsidy < gen0_subsidy, "subsidy must decrease between generations");

        let blocks_per_gen = BLOCKS_PER_GENERATION as u32;
        let expected = PREMINE_MAX_SIZE + gen0_subsidy.scalar_mul(blocks_per_gen);
        let (supply, _) = monetary_supplies(BlockHeight::from(BLOCKS_PER_GENERATION));
        assert_eq!(expected, supply);
    }
}
