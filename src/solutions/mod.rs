pub mod collatz_sequence;
pub mod maximum_sale_items_ii;
pub mod maximum_substring_without_repition;
pub mod maximum_twin_sum_of_list_node;
pub mod minimum_moves_to_equal_array;
pub mod remove_duplicate_from_sroted_array;
pub mod valid_number;

pub use collatz_sequence::CollatzSequence;
pub use maximum_sale_items_ii::MaximumSaleItemsII;
pub use maximum_substring_without_repition::MaximumSubstringWithoutRepition;
pub use maximum_twin_sum_of_list_node::MaximumTwinSum;
pub use minimum_moves_to_equal_array::MinMovesEqualArray;
pub use remove_duplicate_from_sroted_array::RemoveDuplicateTwo;
pub use valid_number::ValidNumber;

pub fn all_solutions() -> Vec<Box<dyn crate::solution::Solution>> {
    return vec![
        Box::new(MaximumTwinSum {}),
        Box::new(CollatzSequence {}),
        Box::new(RemoveDuplicateTwo {}),
        Box::new(MaximumSaleItemsII {}),
        Box::new(MinMovesEqualArray {}),
        Box::new(ValidNumber {}),
        Box::new(MaximumSubstringWithoutRepition {}),
    ];
}
