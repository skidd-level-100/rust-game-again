use crate::reality::space::matter::ObjectType;

#[repr(usize)]
#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
pub(crate) enum ItemType {

    Bow,
    Sword,
    Armor,
    Brick,
    Gate,
    Spike,

}

const ITEM_COUNT: usize = 6; // dont get me started on this. i want to use mem::variant_count::<ItemType>() but "its not stable for consts yet" whatever that means
pub(crate) type Items = [Option<Item>; ITEM_COUNT];

pub(crate) fn blank_array_of_items() -> Items {
    let items: Items = std::array::from_fn(|_| None);
    items
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Item {

    r#type: ItemType,
    count: usize,

}

impl ItemType {

    pub(crate) fn to_object_type(&self) -> ObjectType {
        match self {
            ItemType::Brick => ObjectType::Brick,
            ItemType::Gate => ObjectType::Gate,
            ItemType::Spike => ObjectType::Spike,
            _ => panic!("item object mis-match"),
        }
    }

}

impl Item {

    pub(crate) fn new(item_type: ItemType) -> Item {
        Item {
            r#type: item_type,
            count: 0,
        }
    }

    pub(crate) fn get_count(&self) -> usize {
        self.count
    }

    //mwahah
    pub(crate) fn get_count_from_option(item: &Option<Item>) -> usize {

        match item {
            None => 0,
            Some(item) => item.get_count()
        }

    }

}


#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Inventory{
    items: Items,
}

impl Inventory {

    // creates an empty inventory
   pub(crate) fn new() -> Inventory {

        Inventory {
            items: blank_array_of_items()
        }

    }   


    // add or subtract from inv, below it are nicer names for syntax reasons
    fn change_item_count(&mut self, item_type: ItemType, amount: usize, add_true_sub_false: bool){
        
        // 0 means nothing happens
        if (amount < 1 ) {return}

        let index = item_type as usize;
        match &mut self.items[index] { // the &mut is BS but works
            None => {
                
                if (! add_true_sub_false) { return } // cant subtract a nothing

                let insert_item = Item { r#type: item_type, count: amount};
                self.items[index] = Some(insert_item);

            }
            Some(item) => {
                item.r#type = item_type;
                if add_true_sub_false {
                    item.count = item.count.saturating_add(amount);
                } else {
                    item.count = item.count.saturating_sub(amount);
                }
            }
        }
    }

    // adds `amount` of the given item type to the inventory.
    pub(crate) fn add_item(&mut self, item_type: ItemType, amount: usize) {
        self.change_item_count(item_type, amount, true);
    }

    pub(crate) fn lose_item(&mut self, item_type: ItemType, amount: usize) {
        self.change_item_count(item_type, amount, false);
    }

    // read-only access to an items data
    pub(crate) fn get(&self, item_type: ItemType) -> &Option<Item> {
        
        &self.items[item_type as usize]

    }

    // do i have enough of item?
    pub(crate) fn has_enough(&self, item_type: ItemType, amount: usize) -> bool {
        Item::get_count_from_option(self.get(item_type)) >= amount
    }

    // how many items in total do I have?
    pub(crate) fn count_total_items(&self) -> usize {
        let mut sum: usize = 0;
        for item in self.items {
           sum = sum.saturating_add(Item::get_count_from_option(&item));
        }
        sum
    }

    pub(crate) fn consume_inv(&mut self, other_inv: Inventory){
        for item in other_inv.items.iter() {
            match item {
                None => {},
                Some(item) => self.add_item(item.r#type, item.count),
            }
        }
    }

}