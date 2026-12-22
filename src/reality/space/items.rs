// Items are metadata for objects. Solid item objects use matter::ObjectType::Container(Inventory)

#[repr(usize)]
#[derive(Copy, Clone, PartialEq, Eq, Hash)]
pub enum ItemType {

    Bow,
    Sword,
    Armor,
    Brick,
    Door,
    Spike,
    Garbage,

}
// dont count Garbage its a placeholder for Inventory::new()
const ITEM_COUNT: usize = 6; // dont get me started on this. i want to use mem::variant_count::<ItemType>() but "its not stable for consts yet" whatever that means
type Items = [Item; ITEM_COUNT];

#[derive(Copy,Clone)]
pub struct Item {

    r#type: ItemType,
    count: usize,
    subtract_on_use: bool,

}

impl Item {

    pub fn new(item_type: ItemType) -> Item {
        Item {
            r#type: item_type,
            count: 0,
            // blocks/placeables consume on use, utils are perm
            subtract_on_use: match item_type {
                ItemType::Spike | ItemType::Brick | ItemType::Door => true,
                _ => false,
            },
        }
    }

    pub fn get_count(&self) -> usize {
        return self.count
    }

}

pub struct Inventory{
    items: Items,
    check_crafting: bool,
}

impl Inventory {

    // creates an empty inventory
   pub fn new() -> Inventory {

       let mut items = [Item::new(ItemType::Garbage); ITEM_COUNT]; // requires Copy + Default-like

        return Inventory {
            items,
            check_crafting: true, // game loop checks if it can craft an item (for containers)
        }

    }   

    // adds `amount` of the given item type to the inventory.
    pub fn add_item(&mut self, item_type: ItemType, amount: usize) {
        // clamp this item's stack at usize::MAX
        let mut item = &mut self.items[item_type as usize];
        if (item.r#type != item_type) {
            item.r#type = item_type;
        }
        self.check_crafting = true; // next loop checks if it can make an item.
        item.count = item.count.saturating_add(amount);
    }

    pub fn lose_item(&mut self, item_type: ItemType, amount: usize) {
        let mut item = &mut self.items[item_type as usize];
        if (item.r#type != item_type) {
            item.r#type = item_type;
        }
        item.count = item.count.saturating_sub(amount);
    }

    // read-only access to an items data
    pub fn get(&self, item_type: ItemType) -> &Item {
        
        return &self.items[item_type as usize];

    }

}