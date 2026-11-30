use crate::market::Price;
// Planted: K2 contracts may not import woodflow (the [[edge]] order is woodflow -> contracts).
use crate::woodflow::Lot;

pub struct Sale(pub Price, pub Lot);
