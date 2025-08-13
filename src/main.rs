#![deny(clippy::all)]
#![forbid(unsafe_code)]
#![allow(deprecated, dead_code)]

pub mod world;

use pixels::{Error, Pixels, SurfaceTexture};
use winit::dpi::LogicalSize;
use winit::event::{Event, WindowEvent};
use winit::event_loop::EventLoop;
use winit::window::WindowAttributes;

use world::cell::{Cell, CellType, ConnectionType};
use world::{Direction, World};

const WIDTH: usize = 30;
const HEIGHT: usize = 30;
const SCALE: usize = 30;

fn main() -> Result<(), Error> {
    let event_loop = EventLoop::new().unwrap();
    let window = {
        let size = LogicalSize::new((WIDTH * SCALE) as f64, (HEIGHT * SCALE) as f64);
        event_loop
            .create_window(
                WindowAttributes::default()
                    .with_title("Hello Pixels")
                    .with_inner_size(size)
                    .with_min_inner_size(size),
            )
            .unwrap()
    };

    let mut pixels = {
        let window_size = window.inner_size();
        let surface_texture = SurfaceTexture::new(window_size.width, window_size.height, &window);
        Pixels::new(
            (WIDTH * SCALE) as u32,
            (HEIGHT * SCALE) as u32,
            surface_texture,
        )?
    };
    let mut world = World::new([Cell::default(); WIDTH * HEIGHT]);
    world[(4, 4)] = Cell::new(CellType::Producer);
    world[(6, 4)] = Cell::new(CellType::Consumer).with_energy(8);
    world.track((6, 4));
    world[(6, 7)] = Cell::new(CellType::Bridge)
        .with_connections(Direction::Up, ConnectionType::Structural)
        .with_connections(Direction::Down, ConnectionType::Structural)
        .with_energy(10);
    world[(6, 8)] = Cell::new(CellType::Bridge)
        .with_connections(Direction::Up, ConnectionType::Structural)
        .with_connections(Direction::Down, ConnectionType::Structural)
        .with_energy(10);
    assert!(world[(6, 7)].is_connected_to(
        &world[(6, 8)],
        ConnectionType::Structural,
        Direction::Down
    ));

    let mut ticks = 0;

    let res = event_loop.run(|event, elwt| {
        // Draw the current frame
        match event {
            Event::WindowEvent {
                event: WindowEvent::RedrawRequested,
                ..
            } => {
                ticks += 1;
                if ticks > 30 {
                    ticks = 0;
                    world.update();
                }
                world.draw(pixels.frame_mut());
                window.request_redraw();

                if let Err(_) = pixels.render() {
                    elwt.exit();
                    return;
                }
            }
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                elwt.exit();
            }
            _ => {}
        }
    });
    res.map_err(|e| Error::UserDefined(Box::new(e)))
}
