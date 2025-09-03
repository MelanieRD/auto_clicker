
use std::time::Duration;
use std::{thread};
use std::{cell::RefCell};
use enigo::{ Button, Mouse, Settings};
use enigo::Enigo;
use rdev::{listen, Event, EventType};



use crate::utils::json_handling::{read_json, write_json, clean_json};
use crate::utils::models::{Coords, Coord};
use crate::utils::graphics::update_picker_saved_counter;
use crate::AppWindow;

pub fn mouse_coordenates(ui: AppWindow) {
    let coords = read_json().unwrap_or_else(|_| Coords { coords: Vec::new() });
    println!("{:?}", coords);

    let captured = RefCell::new(false);
    let callback = move |event: Event| {
        // Solo captura la primera coordenada
        if *captured.borrow() {
            return;
        }
        
        // Chequea si el evento es un clic de bot?n
        if let EventType::ButtonPress(button) = event.event_type {
            if button == rdev::Button::Left { // Solo para el clic izquierdo
                // Marca como capturado para evitar m?s capturas
                *captured.borrow_mut() = true;
                
                // Aqu?, justo después del clic, usamos `enigo` para obtener la posici?n
                let settings = Settings::default();
                let enigo = Enigo::new(&settings).expect("Failed to create Enigo instance");
                
                let location = enigo.location();
                
                match location {
                    Ok((x, y)) => {
                        
                        println!("Captured click at: ({}, {})", x, y);
                       let _ = write_json(Coord { x, y });
                       update_picker_saved_counter(&ui, true);
                      
                        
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

pub fn mouse_click(enigo: &mut Enigo, interval: &Duration, click_type: enigo::Button, click: String, mut times: i32){

   let mut duration =  *interval;
   let coords= read_json().unwrap().coords;

   if duration.as_secs() < 1u64 {
        duration = Duration::from_millis(300);
   }

   
    while times > 0{
    clicker(coords.clone(), duration, enigo, click.clone(),click_type );
     times-=1;
    }

}


fn clicker(coords: Vec<Coord>,duration: Duration, enigo:  &mut Enigo , click: String, click_type: enigo::Button ){
    for coord in &coords{

        thread::sleep( (duration.try_into()).unwrap() );
       // println!("hey {:?} - {:?}", coord, interval);
        enigo.move_mouse(coord.x, coord.y, enigo::Coordinate::Abs).ok();
        println!("{:?}", click_type);

        if click.eq("Double"){
            enigo.button(click_type, enigo::Direction::Click).ok();
            enigo.button(click_type, enigo::Direction::Click).ok();
        
        } else {
            enigo.button(click_type, enigo::Direction::Click).ok();
        }
    }
}