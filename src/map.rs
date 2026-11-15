use bumpalo::Bump;
use clay_layout::{ClayLayoutScope, Color, Declaration, elements::{FloatingAttachPointType, FloatingAttachToElement, FloatingClipTo}, fit, fixed, grow, layout::{LayoutDirection::{LeftToRight, TopToBottom}, Padding}, math::{Dimensions, Vector2}, text::TextConfig};
use crate::{app::PointerData, custom_clay_elements::ImageData, map};
use std::{f64::consts::PI, fmt::format, mem::offset_of};

#[derive(Default, Clone)]
pub struct MapViewPort {
    pub lat: f64,
    pub lon: f64,
    pub zoom: f32
}

#[derive(Default, Clone)]
pub struct MapState {
    pub view_port: MapViewPort,

    /// True if there was dragging action on the last frame
    pub last_frame_drag: bool,
    /// Lat of where dragging started
    pub drag_start_lon: f64,
    /// Lon of where dragging started
    pub drag_start_lat: f64,

}

pub fn to_mercator(lat: f64, lon: f64) -> (f64, f64){
    let x = ((lon + 180.0)/360.0);
    let y = (1.0 - (f64::asinh(f64::tan(lat * PI/180.0))) / PI) / 2.0;
    return (x, y);
}

pub fn from_mercator(x: f64, y: f64) -> (f64, f64){
    let lon = x*360.0 - 180.0;
    let lat = f64::atan(f64::sinh(PI - y*2.0*PI)) * 180.0/PI;
    return (lat, lon);
} 

pub fn render_map<'a>(container: &mut ClayLayoutScope<'a, 'a, ImageData, ()>, map_state: &MapState, new_map_state: &mut MapState, pointer_state: &PointerData, base_id: &str, bump: &'a Bump){

    let debug = true;
    let max_zoom = 18;
    let min_zoom = 5;

    let default_text = TextConfig { color: Color::rgb(0.0, 0.0, 0.0), font_id: 1, font_size: 12, ..Default::default() };

    let min_tile_size = (256 - 64) as f32;
    let max_tile_size = (256 + 64) as f32;

    let mut zoom_frac = map_state.view_port.zoom - map_state.view_port.zoom.floor();

    zoom_frac = (zoom_frac*128.0).floor()/128.0;

    let tile_size = min_tile_size + ((max_tile_size-min_tile_size)*zoom_frac);

    let map_container_id = container.id(base_id);
    // let tile_size = 256.0;
    let n = (2 as f64).powi(map_state.view_port.zoom.ceil() as i32);


    container.with(
        Declaration::new().id(map_container_id)
            .clip(true, true, Vector2 { x: 0.0, y: 0.0 })
        .layout()
            .width(grow!())
            .height(grow!())
        .end()        
        .background_color(Color::u_rgb(0xf2, 0xef, 0xe9)), |c| {


        if let Some(bbox) = c.bounding_box(map_container_id){

            let num_tile_columns = bbox.width/tile_size;
            let num_tile_row = bbox.height/tile_size;
            
            let (x_mercator, y_mercator) = to_mercator(map_state.view_port.lat, map_state.view_port.lon);

            // scale according to current zoom
            // Shift tiles by half the screen to have the current geolocation
            // at the center of the screen
            let x = x_mercator*n - (num_tile_columns as f64)/2.0;
            let y = y_mercator*n - (num_tile_row as f64)/2.0;

            let mut any_hovered = false;
    
            for i in 0..(num_tile_columns.floor() as u32 + 2) {
                for j in 0..(num_tile_row.floor() as u32 + 2){

                    let tile_x = x.floor() as u32 + i;
                    let tile_y = y.floor() as u32 + j;

                    let img_data = bump.alloc( ImageData{ source: format!("https://tile.openstreetmap.org/{:.0}/{:.0}/{:.0}.png", map_state.view_port.zoom.ceil(), tile_x, tile_y) });

                    let x_frac = (x - x.floor()) as f32;
                    let offset_x = tile_size * (i as f32 - x_frac);

                    let y_frac = (y - y.floor()) as f32;
                    let offset_y = tile_size * (j as f32 - y_frac);

                    // let tile_id = bumpalo::format!(in bump, "{}-{}-{}-{}", base_id, map_state.view_port.zoom.floor(), tile_x, tile_y);

                    c.with(Declaration::new()
                        // .id(c.id(&tile_id.to_string()))
                        .floating()
                            .z_index(0)
                            .attach_to(FloatingAttachToElement::Parent)
                            .clip_to(FloatingClipTo::AttachedToParent)
                            .attach_points(FloatingAttachPointType::LeftTop, FloatingAttachPointType::LeftTop)
                            .dimensions(Dimensions{width: tile_size, height: tile_size})
                            .offset(Vector2{ x: offset_x, y: offset_y})
                            
                        .end(), |c|{

                        let mut img_dec: Declaration<'a, ImageData, ()> = Declaration::new();

                        if c.hovered() {
                            any_hovered = true;
                        }

                        c.with(img_dec.layout().width(fixed!(tile_size)).height(fixed!(tile_size)).end().image().data(img_data).end(), |_|{});
                        
                    });

                    if !debug{
                        continue;
                    }

                    c.with(Declaration::new()
                        .floating()
                            .z_index(1)
                            .attach_to(FloatingAttachToElement::Parent)
                            .clip_to(FloatingClipTo::AttachedToParent)
                            .attach_points(FloatingAttachPointType::LeftTop, FloatingAttachPointType::LeftTop)
                            .dimensions(Dimensions{width: tile_size, height: tile_size})
                            .offset(Vector2{ x: offset_x, y: offset_y})
                        .end()
                        .border()
                            .all_directions(1)
                            .color(Color::rgb(0.0, 0.0, 0.0))
                        .end(), |c|{

                            if c.hovered() {
                                any_hovered = true;
                            }

                            // let ij_str = bumpalo::format!(in bump, "(i: {}, j: {})", i, j);

                            // c.text(&ij_str, default_text.end());

                        });

                }
            }

            // Reset dragging
            new_map_state.last_frame_drag = false;

            // pointer interaction
            if any_hovered && (pointer_state.is_mouse_down || pointer_state.is_touch_down) {

                new_map_state.last_frame_drag = true;

                // xy pointer coordinates relative to map container
                let pointer_x = pointer_state.mouse_position_x - bbox.x;
                let pointer_y = pointer_state.mouse_position_y - bbox.y;

                // Convert to mercator by diving by tile size, undoing the centering and zoom level
                let pointer_mercator_x = x_mercator + (pointer_x as f64/tile_size as f64 + (num_tile_columns as f64)/2.0)/n as f64;
                let pointer_mercator_y = y_mercator + (pointer_y as f64/tile_size as f64 + (num_tile_row     as f64)/2.0)/n as f64;

                let (pointer_lat, pointer_lon) = from_mercator(pointer_mercator_x, pointer_mercator_y);

                if map_state.last_frame_drag {
                    new_map_state.view_port.lat = map_state.view_port.lat - (pointer_lat - map_state.drag_start_lat);
                    new_map_state.view_port.lon = map_state.view_port.lon - (pointer_lon - map_state.drag_start_lon);
                }
                else {
                    new_map_state.drag_start_lat = pointer_lat;
                    new_map_state.drag_start_lon = pointer_lon;
                }

            }

            if pointer_state.mouse_wheel_y.abs() > 1e-6{

                new_map_state.view_port.zoom += pointer_state.mouse_wheel_y/50.0;

                if new_map_state.view_port.zoom > (max_zoom as f32 + 1.0 - 1e-6){
                    new_map_state.view_port.zoom = max_zoom as f32 + 1.0 - 1e-6
                }

                 if new_map_state.view_port.zoom < (min_zoom as f32){
                    new_map_state.view_port.zoom = min_zoom as f32;
                }
            }


            let offset_x = tile_size * (num_tile_columns as f32/2.0 );

            let offset_y = tile_size * (num_tile_row as f32 /2.0);

            if debug {
                
                c.with(Declaration::new()
                    .floating()
                    .z_index(30)
                    .attach_to(FloatingAttachToElement::Parent)
                    .clip_to(FloatingClipTo::AttachedToParent)
                    // .attach_points(FloatingAttachPointType::LeftBottom, FloatingAttachPointType::LeftBottom)
                    .dimensions(Dimensions{width: 5.0, height: 5.0})
                    .offset(Vector2{ x: offset_x, y: offset_y})
                    .end()
                    .background_color(Color::rgb(0.0, 0.0, 0.0)), |_|{});

                let lat_str = bumpalo::format!(in bump, "Lat:  {:.5}", map_state.view_port.lat);
                let lon_str = bumpalo::format!(in bump, "Lon:  {:.5}", map_state.view_port.lon);
                let zoom_str = bumpalo::format!(in bump, "Zoom: {:.2}", map_state.view_port.zoom);


                c.with(Declaration::new()
                .floating()
                    .z_index(22)
                    .attach_to(FloatingAttachToElement::Parent)
                    .clip_to(FloatingClipTo::AttachedToParent)
                    .attach_points(FloatingAttachPointType::LeftBottom, FloatingAttachPointType::LeftBottom)
                    // .dimensions(Dimensions{width: tile_size, height: tile_size})
                    // .offset(Vector2{ x: offset_x, y: offset_y})
                .end()
                .layout()
                    .direction(TopToBottom)
                    .padding(Padding::all(5))
                    .height(fit!())
                .end()
                
                .background_color(Color::rgb(0.0, 0.0, 0.0)), |c|{

                    c.text("Map state", default_text.end());
                    c.text(&lat_str, default_text.end());
                    c.text(&lon_str, default_text.end());
                    c.text(&zoom_str, default_text.end());

                    
                });
            }


        }

    });

}

// pub fn add_map_interaction<'a>(clay: &mut ClayLayoutScope<'a, 'a, ImageData, ()>, ){

// }