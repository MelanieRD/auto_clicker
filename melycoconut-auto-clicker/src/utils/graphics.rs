
use slint::{SharedString};
use crate::AppWindow;



pub fn update_picker_saved_counter(ui_handle: &AppWindow, increase: bool){ 
 
    let mut current_value = ui_handle.get_pick_saved_counter().parse().unwrap_or(0);
  if  increase { current_value+=1; } 
  else { current_value = 0;}

  ui_handle.set_pick_saved_counter(SharedString::from((current_value).to_string()));
}