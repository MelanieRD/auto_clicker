// Prevent console window in addition to Slint window in Windows release builds when, e.g., starting the app via file manager. Ignored on other platforms.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::time::Duration;

use enigo::{Enigo, Settings};
use slint::{ComponentHandle, SharedString};
use crate::utils::json_handling::{read_json, clean_json};
use crate::utils::graphics::update_picker_saved_counter;
use crate::utils::mouse_handling::{mouse_coordenates, mouse_click};

mod utils;

slint::include_modules!();




fn main() -> Result<(), Box<dyn std::error::Error>> {

    let ui = AppWindow::new().unwrap();
    let ui_weak = ui.as_weak();
    
    let mut enigo = Enigo::new(&Settings::default()).unwrap();

    let json_coords =  read_json().unwrap();
    ui.set_pick_saved_counter(SharedString::from((json_coords.coords.len()).to_string()));

    let mut interval: time::Duration = time::Duration::seconds(5i64);
   
        ui.on_start_clicker ({
                
            let ui_handle = ui_weak.clone();
            move||{
            
                let ui = ui_handle.unwrap();
                //interval
                let hours =  ui.get_hours().parse().unwrap_or(0);
                let mins =   ui.get_mins().parse().unwrap_or(0);
                let secs = ui.get_secs().parse().unwrap_or(0);
                let ms = ui.get_ms().parse().unwrap_or(0);

                //mouse
                let mouse_button_type = ui.get_mouse_button_type().to_string();
                let click_type = ui.get_click_type().to_string();

                // times
                let times = ui.get_times().parse().unwrap_or(1);
                
              

                println!("hours:{}, min: {}, secs: {}, ms:{}", hours, mins, secs, ms);

                 interval = time::Duration::seconds(secs as i64)
                + time::Duration::minutes(mins as i64)
                + time::Duration::hours(hours as i64)
                + time::Duration::milliseconds(ms as i64)
                + time::Duration::milliseconds(30 as i64); //thats for the click 

                println!("El autoclicker esperará por: {:?}", interval);



                mouse_click(&mut enigo, &interval.try_into().unwrap(), mouse_type_match(mouse_button_type.as_str()), click_type, times);
            }
            

        });

        ui.on_clear_button({
            let ui_handle = ui_weak.clone();
            move||{
            clean_json().ok();
            if let Some(ui) = ui_handle.upgrade() {
                update_picker_saved_counter(&ui, false);
            }
            }
        });
    

    ui.on_add_coords({
        move || {
            println!("boton agregar manual presionado");
         
        }
    });

    ui.on_pick_coords({
        let ui_handle = ui_weak.clone();

        move || {
            let ui =ui_handle.unwrap();
            mouse_coordenates(ui); 
            
    }});

    // Radio button behavior for repeat options
    ui.on_repeat_times_clicked({
        let ui_handle = ui_weak.clone();
        move || {
            if let Some(ui) = ui_handle.upgrade() {
                ui.set_repeat_times_selected(true);
                ui.set_repeat_until_stopped_selected(false);
            }
        }
    });

    ui.on_repeat_until_stopped_clicked({
        let ui_handle = ui_weak.clone();
        move || {
            if let Some(ui) = ui_handle.upgrade() {
                ui.set_repeat_times_selected(false);
                ui.set_repeat_until_stopped_selected(true);
            }
        }
    });

    // Radio button behavior for location options
    ui.on_current_mouse_location_clicked({
        let ui_handle = ui_weak.clone();
        move || {
            if let Some(ui) = ui_handle.upgrade() {
                ui.set_current_mouse_location_selected(true);
                ui.set_pick_locations_selected(false);
            }
        }
    });

    ui.on_pick_locations_clicked({
        let ui_handle = ui_weak.clone();
        move || {
            if let Some(ui) = ui_handle.upgrade() {
                ui.set_current_mouse_location_selected(false);
                ui.set_pick_locations_selected(true);
            }
        }
    });
    
    ui.run()?;

    Ok(())
}



fn mouse_type_match(mouse_type: &str) -> enigo::Button{

   match mouse_type {

    "Right" => enigo::Button::Right,
    "Middle"=> enigo::Button::Middle,
    _=> enigo::Button::Left
   }

}
