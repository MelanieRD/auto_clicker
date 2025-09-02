// Prevent console window in addition to Slint window in Windows release builds when, e.g., starting the app via file manager. Ignored on other platforms.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]


use std::fs::OpenOptions;
use std::{fs, io};
use std::{cell::RefCell};
use enigo::{ Mouse, Settings};
use enigo::Enigo;
use rdev::{listen, Event, EventType};
use serde::de::value::Error;
use serde::{Deserialize, Serialize};
use serde_json::{from_str, Value};
use slint::ComponentHandle;
use std::io::Write;
use std::fmt::Display;




slint::include_modules!();
#[derive(Serialize, Deserialize, Debug, Clone)] 
struct Coord{
    x:i32,
    y:i32
}

#[derive(Serialize, Deserialize, Debug, Clone)] 
struct Coords{
   coords: Vec<Coord>
}


fn main() -> Result<(), Box<dyn std::error::Error>> {

    let ui = AppWindow::new().unwrap();
    let ui_handle = ui.clone_strong();

    //interval
        ui.on_start_clicker (move||{
            let hours =  ui_handle.get_hours().parse().unwrap_or(0);
            let mins =   ui_handle.get_mins().parse().unwrap_or(0);
            let secs = ui_handle.get_secs().parse().unwrap_or(0);
            let ms = ui_handle.get_ms().parse().unwrap_or(0);

            println!("hours:{}, min: {}, secs: {}, ms:{}", hours, mins, secs, ms);

            let interval = time::Duration::seconds(secs as i64)
            + time::Duration::minutes(mins as i64)
            + time::Duration::hours(hours as i64)
            + time::Duration::milliseconds(ms as i64);

            println!("El autoclicker esperará por: {:?}", interval);

            mouse_coordenates();

        });

        ui.on_clear_button(||{clean_json();});
    
  



   

    ui.on_add_coords({
        move || {
            println!("boton agregar manual presionado");
         
        }
    });

    ui.on_pick_coords(move || {
    //  mouse_coordenates(tx);
    });
    

    /* 
    ui.on_request_increase_value({
        let ui_handle = ui.as_weak();
        move || {
            let ui = ui_handle.unwrap();
            ui.set_counter(ui.get_counter() + 1);
        }
    });*/
   
    ui.run()?;

    Ok(())
}


fn mouse_coordenates() {
    let coords = read_json().unwrap_or_else(|_| Coords { coords: Vec::new() });
    println!("{:?}", coords);

    let captured = RefCell::new(false);
    let callback = move |event: Event| {
        // Solo captura la primera coordenada
        if *captured.borrow() {
            return;
        }
        
        // Chequea si el evento es un clic de botón
        if let EventType::ButtonPress(button) = event.event_type {
            if button == rdev::Button::Left { // Solo para el clic izquierdo
                // Marca como capturado para evitar más capturas
                *captured.borrow_mut() = true;
                
                // Aquí, justo después del clic, usamos `enigo` para obtener la posición
                let settings = Settings::default();
                let enigo = Enigo::new(&settings).expect("Failed to create Enigo instance");
                
                let location = enigo.location();
                
                match location {
                    Ok((x, y)) => {
                        
                        println!("Captured click at: ({}, {})", x, y);
                       let _ = write_json(Coord { x, y });
                      
                        
                    }
                    Err(e) => {
                        eprintln!("Failed to get mouse location: {:?}", e);
                    }
                }
            }
        }
    };
    
    if let Err(error) = listen(callback) {
        eprintln!("Error listening for events: {:?}", error);
    }
}


fn read_json() -> Result<Coords, Error> {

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

fn write_json(coord: Coord) -> io::Result<()>{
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
fn clean_json()-> io::Result<()>{
    let file_path = "src/coords.json";
    let updated_json: Value = serde_json::from_str(r#"{"coords": []}"#).unwrap();

    let json_string = serde_json::to_string_pretty(&updated_json)?;

    let mut file = fs::File::create(file_path)?;
    file.write_all(json_string.as_bytes())?;


    Ok(())   
}
pub struct Clicker;

/* 
impl Mouse for Clicker{

    fn button(&mut self, button: Button, direction: enigo::Direction) -> enigo::InputResult<()> {
        
    }

    fn move_mouse(&mut self, x: i32, y: i32, coordinate: Coordinate) -> enigo::InputResult<()> {
        
    }

    fn scroll(&mut self, length: i32, axis: enigo::Axis) -> enigo::InputResult<()> {
        
    }

    fn main_display(&self) -> enigo::InputResult<(i32, i32)> {
        
    }

    fn location(&self) -> enigo::InputResult<(i32, i32)> {
        
    }

} */
