
use std::{fs, io};
use serde::de::value::Error;
use serde_json::{Value};
use std::io::Write;


use crate::utils::models::{Coord, Coords};


   pub fn read_json() -> Result<Coords, Error> {

        let file_path = "src/coords.json";
        println!("Leyendo el archivo en: {}", file_path);
     
        let contents = fs::read_to_string(file_path);
     
     
        // 3. Deserializa la cadena de texto a la estructura de Rust
        // `from_str` toma el String y lo convierte a la estructura `Config`
        let coords: Coords = serde_json::from_str(&contents.unwrap()).unwrap();
        println!("Contenido del archivo: {:?}", coords);
     
        // Ahora puedes acceder a los datos de la estructura
        println!("\nDatos de configuración leídos:");
        Ok(coords)
     }
     
    pub fn write_json(coord: Coord) -> io::Result<()>{
         let file_path = "src/coords.json";
     
         let mut coords_data: Coords = if let Ok(contents) = fs::read_to_string(file_path) {
             serde_json::from_str(&contents).unwrap_or_else(|_| Coords { coords: Vec::new() })
         } else {
             Coords { coords: Vec::new() }
         };
     
         coords_data.coords.push(coord);
     
         let updated_json = serde_json::to_string_pretty(&coords_data)?;
     
         let mut file = fs::File::create(file_path)?;
         file.write_all(updated_json.as_bytes())?;
     
         Ok(())
     }
   pub   fn clean_json()-> io::Result<()>{
         let file_path = "src/coords.json";
         let updated_json: Value = serde_json::from_str(r#"{"coords": []}"#).unwrap();
     
         let json_string = serde_json::to_string_pretty(&updated_json)?;
     
         let mut file = fs::File::create(file_path)?;
         file.write_all(json_string.as_bytes())?;
     
     
         Ok(())   
     }
     
