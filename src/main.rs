use std::time::{Duration, Instant};

use minifb::{Key, MouseButton, MouseMode, Window, WindowOptions};

const ANCHO_VENTANA: usize = 1600;
const ALTO_VENTANA: usize = 900;
const TAM_CELDA: usize = 10;
const TIEMPO_ACTUALIZACION: u64 = 100;

fn main() {
    let mut window = Window::new(
        "CONWAY - DESACTIVADO",
        ANCHO_VENTANA,
        ALTO_VENTANA,
        WindowOptions::default(),
    ).unwrap();

    window.set_target_fps(60);

    let alto: usize = ALTO_VENTANA / TAM_CELDA;
    let ancho: usize = ANCHO_VENTANA / TAM_CELDA;  

    let mut matriz_general: Vec<Vec<bool>>   = vec![vec![false;ancho];alto];

    let mut buffer: Vec<u32> = vec![0x000000; ANCHO_VENTANA * ALTO_VENTANA];

    let mut activate_conway : bool = false;
    let mut timer_conway: bool = false;

    let mut tiempo_restante = Duration::from_millis(TIEMPO_ACTUALIZACION);
    let tiempo_reset = Duration::from_millis(TIEMPO_ACTUALIZACION);

    let mut ultimo_frame = Instant::now();

    while window.is_open() && !window.is_key_down(Key::Escape) {

        if window.get_mouse_down(MouseButton::Left) {
            if let Some((mouse_x, mouse_y)) = window.get_mouse_pos(MouseMode::Discard) {
                let celda_x = mouse_x as usize / TAM_CELDA;
                let celda_y = mouse_y as usize / TAM_CELDA;

                if celda_x < ancho && celda_y < alto {
                    matriz_general[celda_y][celda_x] = true;
                }
            }
        }

       if window.is_key_pressed(Key::Enter, minifb::KeyRepeat::No) {
            activate_conway = !activate_conway;

            if activate_conway{
                window.set_title("CONWAY - ACTIVADO");
            }
            else{
                window.set_title("CONWAY - DESACTIVADO");
            }
       }

        let ahora = Instant::now();
        let delta = ahora - ultimo_frame;
        ultimo_frame = ahora;

        if delta >= tiempo_restante {
            tiempo_restante = tiempo_reset;
            timer_conway = true;
        } else {
            tiempo_restante -= delta;
        }

       if activate_conway && timer_conway{
            //println!("CONWAY!");
            matriz_general = logica_conway_matriz(&matriz_general,alto,ancho);
            timer_conway = false;
       }

        for pixel in buffer.iter_mut() {
            *pixel = 0x000000; // negro
        }      
        let color_grilla: u32 = 0x202020;
        for y in 0..matriz_general.len() {
            for x in 0..matriz_general[y].len() {

                let color: u32 = if matriz_general[y][x] {
                    0xFFFFFF
                } else {
                    0x000000
                };

                for py in 0..TAM_CELDA {
                    for px in 0..TAM_CELDA {
                        let pixel_x = x * TAM_CELDA + px;
                        let pixel_y = y * TAM_CELDA + py;

                        if pixel_x < ANCHO_VENTANA && pixel_y < ALTO_VENTANA {
                            let es_linea_grilla = px == 0 || py == 0;

                            if pixel_x < ANCHO_VENTANA && pixel_y < ALTO_VENTANA {
                                buffer[pixel_y * ANCHO_VENTANA + pixel_x] = color;
                            }
                            buffer[pixel_y * ANCHO_VENTANA + pixel_x] = if es_linea_grilla {
                                color_grilla
                            } else {
                                color
                            };
                        }                        
                    }
                }
            }
        }       

        window
            .update_with_buffer(&buffer, ANCHO_VENTANA, ALTO_VENTANA)
            .unwrap();
    }



    println!("Hello, world!");
}

fn logica_conway_matriz(matriz :  &Vec<Vec<bool>>, alto: usize, ancho: usize) ->  Vec<Vec<bool>>{
    let mut nueva_matriz: Vec<Vec<bool>>   = vec![vec![false;ancho];alto];

    (0..alto).for_each(|x: usize| {
        (0..ancho).for_each(|y: usize| {
            
            let celda: bool = matriz[x][y];

            let mut cantidad_disponible: i32 = 0;
            let mut muertas: i32 = 0;

            for j in -1..=1 {
                for z in -1..=1{
                    if j == 0 && z == 0
                    {
                        continue;
                    }
                    
                    let vecino_x: isize = x as isize - j;
                    let vecino_y: isize = y as isize - z;

                    if vecino_x < 0 || vecino_y < 0 ||
                    vecino_x as usize >= alto || 
                    vecino_y as usize >= ancho 
                    {
                        continue;
                    }

                    cantidad_disponible += 1;

                    let celda_vecina: bool = matriz[vecino_x as usize][vecino_y as usize];

                    // Si la celda vecina esta muerta entonces se suma 1
                    if !celda_vecina {
                        muertas += 1;
                    }
                }                
            }

            let vivas: i32 = cantidad_disponible - muertas;

            //1. Si una celda viva tiene menos de 2 vecinas vivas:  muere por soledad.
            if celda{
                if vivas < 2{
                    nueva_matriz[x][y] = false;
                }
                //3. Si una celda viva tiene más de 3 vecinas vivas: muere por sobrepoblación.
                else if vivas > 3{
                     nueva_matriz[x][y] = false;
                }
                //2. Si una celda viva tiene 2 o 3 vecinas vivas: sigue viva.
                else{
                     nueva_matriz[x][y] = true;
                }
            }
            //4. Si una celda muerta tiene exactamente 3 vecinas vivas: nace una nueva celda viva.
            else if vivas == 3{
                nueva_matriz[x][y] = true;
            }
            else{
                //println!("Error de logica en x:{x} e y:{y} - cantidad: vivas: {vivas}");
                nueva_matriz[x][y] = false;
            }           

        });
    });
    return nueva_matriz;
}
