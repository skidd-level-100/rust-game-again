// Items are metadata for objects. Solid item objects use matter::ObjectType::Container(Inventory)

#[repr(usize)]
#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
pub enum ItemType {

    Bow,
    Sword,
    Armor,
    Brick,
    Gate,
    Spike,

}
// dont count Garbage its a placeholder for Inventory::new()
const ITEM_COUNT: usize = 6; // dont get me started on this. i want to use mem::variant_count::<ItemType>() but "its not stable for consts yet" whatever that means
type Items = [Option<Item>; ITEM_COUNT];

#[derive(Clone, Copy, Debug)]
pub struct Item {

    r#type: ItemType,
    count: usize,

}

impl Item {

    pub fn new(item_type: ItemType) -> Item {
        Item {
            r#type: item_type,
            count: 0,
        }
    }

    pub fn get_count(&self) -> usize {
        return self.count
    }

}

#[derive(Clone, Copy, Debug)]
pub struct Inventory{
    items: Items,
}

impl Inventory {

    // creates an empty inventory
   pub fn new() -> Inventory {

       let mut items = [Some(Item { r#type: ItemType::Brick, count: 0}); ITEM_COUNT]; // requires Copy + Default-like

        return Inventory {
            items,
        }

    }   


    // add or subtract from inv, below it are nicer names for syntax reasons
    fn change_item_count(&mut self, item_type: ItemType, amount: usize, add_true_sub_false: bool){
        
        // 0 means nothing happens
        if (amount < 1 ) {return}

        let index = item_type as usize;
        match &mut self.items[index] { // the &mut is BS but works
            None => {}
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
    pub fn add_item(&mut self, item_type: ItemType, amount: usize) {
        self.change_item_count(item_type, amount, true);
    }

    pub fn lose_item(&mut self, item_type: ItemType, amount: usize) {
        self.change_item_count(item_type, amount, false);
    }

    // read-only access to an items data
    pub fn get(&self, item_type: ItemType) -> &Option<Item> {
        
        return &self.items[item_type as usize];

    }

    pub fn consume_inv(&mut self, other_inv: Inventory){
        for item in other_inv.items.iter() {
            match item {
                None => {},
                Some(item) => self.add_item(item.r#type, item.count),
            }
        }
    }

}