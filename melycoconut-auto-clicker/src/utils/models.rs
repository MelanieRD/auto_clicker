

use serde::{Deserialize, Serialize};


#[derive(Serialize, Deserialize, Debug, Clone)] 
pub struct Coord{
   pub x:i32,
   pub  y:i32
}

#[derive(Serialize, Deserialize, Debug, Clone)] 
pub struct Coords{
  pub coords: Vec<Coord>
}

