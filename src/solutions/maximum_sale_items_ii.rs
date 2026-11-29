use crate::{dmsg, imsg, solution::Solution, utils::Scanner};

pub struct MaximumSaleItemsII {}

#[derive(Clone)]
pub struct Item {
    index: i32,
    factor: i32,
    price: i32,
}

impl MaximumSaleItemsII {
    pub fn maximum_sale_items(&self, items: Vec<Item>, budget: i32) -> i32 {
        // buy as many items as possible, so as to maximize free copies
        // items themselves have no real identity, all are the same, essentially

        let mut sorted_items: Vec<Item> = items.clone();
        let mut remaining_budget: i32 = budget;
        sorted_items.sort_by_key(|i| i.price);

        let mut picked_items: Vec<Item> = Vec::new();
        for item in items {
            if MaximumSaleItemsII::can_be_had_for_free(&picked_items, &item) {
                picked_items.push(item);
                continue;
            }

            if remaining_budget < item.price {
                break;
            }

            remaining_budget -= item.price;
            picked_items.push(item);
        }

        picked_items.len() as i32
    }

    fn can_be_had_for_free(picked_items: &Vec<Item>, current_item: &Item) -> bool {
        for item in picked_items {
            if MaximumSaleItemsII::is_eligible_for_free(item, current_item) {
                return true;
            }
        }

        return false;
    }

    fn is_eligible_for_free(item_against: &Item, candidate_item: &Item) -> bool {
        if item_against.index == candidate_item.index {
            return false;
        }

        if candidate_item.factor % item_against.factor != 0 {
            return false;
        }

        true
    }
}

impl Solution for MaximumSaleItemsII {
    fn name(&self) -> &str {
        "maximum_sale_items_ii"
    }

    fn solve(&self) -> Option<Box<dyn std::any::Any>> {
        let mut sc: Scanner = Scanner::new();

        imsg!("Enter the total number of items: ");
        let n: i32 = sc.next();

        let mut items: Vec<Item> = Vec::new();

        dmsg!("Enter the item details in order: ");
        for i in 0..n {
            imsg!("Enter item {i} details: ");
            let item_tmp: Vec<i32> = sc.read_vec(2);

            let item: Item = Item {
                index: i,
                factor: item_tmp[0],
                price: item_tmp[1],
            };

            items.push(item);
        }

        imsg!("Enter the buget: ");
        let budget: i32 = sc.next();

        let res: i32 = self.maximum_sale_items(items, budget);
        Some(Box::new(res))
    }
}
