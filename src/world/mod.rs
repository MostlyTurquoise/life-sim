pub mod cell;

use std::{
    collections::HashSet,
    ops::{Index, IndexMut},
};

use cell::{Cell, CellType, ConnectionType};

use crate::{HEIGHT, SCALE, WIDTH};

pub fn sides_around(i: usize) -> [usize; 4] {
    [i - 1, i - WIDTH, i + 1, i + WIDTH]
}

#[derive(Copy, Clone, PartialEq, Debug)]
pub enum Direction {
    Up = 0,
    Down = 1,
    Left = 2,
    Right = 3,
}

impl TryFrom<usize> for Direction {
    type Error = ();
    fn try_from(value: usize) -> Result<Self, Self::Error> {
        match value {
            x if x == Direction::Up as usize => Ok(Direction::Up),
            x if x == Direction::Left as usize => Ok(Direction::Left),
            x if x == Direction::Down as usize => Ok(Direction::Down),
            x if x == Direction::Right as usize => Ok(Direction::Right),
            _ => Err(()),
        }
    }
}

impl Direction {
    pub fn opposite(&self) -> Self {
        if *self == Direction::Up || *self == Direction::Left {
            (*self as usize + 1)
                .try_into()
                .expect("valid subtraction result")
        } else {
            (*self as usize - 1)
                .try_into()
                .expect("valid addition result")
        }
    }
}

pub struct World {
    cells: [Cell; (WIDTH * HEIGHT) as usize],
    blank_connections: Vec<HashSet<usize>>,
    neural_connections: Vec<HashSet<usize>>,
    metabolic_connections: Vec<HashSet<usize>>,
    structural_connections: Vec<HashSet<usize>>,
    tracked_cells: Vec<usize>,
}

impl World {
    pub fn new(cells: [Cell; WIDTH * HEIGHT]) -> Self {
        Self {
            cells,
            blank_connections: Vec::new(),
            metabolic_connections: Vec::new(),
            neural_connections: Vec::new(),
            structural_connections: Vec::new(),
            tracked_cells: Vec::new(),
        }
    }

    pub fn update(&mut self) {
        println!("New Tick");
        // Track
        for cell in self.tracked_cells.iter() {
            println!("{} = {:?}", *cell, self.cells[*cell])
        }

        // dbg!(self.cells[125]);
        // Move
        // Consume
        let mut ate = HashSet::new();
        for i in 1..self.cells.len() {
            let cell = self.cells[i];
            if cell.cell_type == CellType::Consumer {
                for k in sides_around(i) {
                    if self.cells.get(k).unwrap_or(&Cell::never()).cell_type == CellType::Food
                        && self.cells.get(k).unwrap_or(&Cell::never()).energy == -1
                    {
                        self.cells[k].energy = 0;
                        ate.insert(i);
                        break;
                    }
                }
            }
        }

        // Feed
        for i in ate {
            let metabolic_network = self.metabolic_connections.iter().find(|v| v.contains(&i));

            if let Some(m_net) = metabolic_network {
                let c = **m_net
                    .iter()
                    .filter(|a| self.cells[**a].energy >= 0)
                    .collect::<Vec<_>>()
                    .select_nth_unstable_by(0, |a, b| {
                        match self.cells[**a].energy - self.cells[**b].energy {
                            x if x > 0 => std::cmp::Ordering::Greater,
                            x if x < 0 => std::cmp::Ordering::Less,
                            _ => std::cmp::Ordering::Equal,
                        }
                    })
                    .1;
                self.cells[c].energy = self.cells[c].energy.saturating_add(8);
            } else {
                if self.cells[i].energy >= 0 {
                    self.cells[i].energy = self.cells[i].energy.saturating_add(8)
                }
            }
        }

        // Produce
        for i in 1..self.cells.len() {
            let cell = self.cells[i];
            if cell.cell_type == CellType::Producer {
                for k in sides_around(i) {
                    if self.cells.get(k).unwrap_or(&Cell::never()).cell_type == CellType::None
                        && self.cells.get(k).unwrap_or(&Cell::never()).energy == -1
                    {
                        self.cells[k] = Cell::food();
                        break;
                    }
                }
            }
        }
        // Die
        // Free
        for i in 1..self.cells.len() {
            let cell = self.cells[i];
            if cell.energy == 0 {
                self.cells[i] = Cell::default();
            }
        }
        // Age
        for i in 1..self.cells.len() {
            let cell = self.cells[i];
            if cell.energy != -1 {
                self.cells[i].energy -= 1;
            }
        }
    }

    pub fn draw(&self, frame: &mut [u8]) {
        for (i, pixel) in frame.chunks_exact_mut(4).enumerate() {
            let x_pos = (i % (WIDTH * SCALE)) / SCALE;
            let y_pos = (i / (WIDTH * SCALE)) / SCALE;
            let rgba = match self.cells[y_pos * WIDTH + x_pos].cell_type {
                CellType::Food => [0x33, 0x33, 0xaa, 0xff],
                CellType::Consumer => [0xff, 0xcc, 0x00, 0xff],
                CellType::Producer => [0x00, 0xff, 0x00, 0xff],
                CellType::Bridge => [0xaa, 0xaa, 0x88, 0xff],
                CellType::None => [0x11, 0x11, 0x11, 0xff],
                _ => [0x00, 0x00, 0x00, 0xff],
            };

            pixel.copy_from_slice(&rgba);
        }
    }

    fn get_metabolic_network_of(&mut self, cell: usize) -> &HashSet<usize> {
        let mut existing_network = None;
        for m_net in self.metabolic_connections.iter() {
            if m_net.contains(&cell) {
                existing_network = Some(m_net);
                break;
            }
        }
        if let Some(network) = existing_network {
            self.metabolic_connections.push(*network);
            self.metabolic_connections
                .last()
                .expect("last value to exist")
        } else {
            let mut boundary = vec![cell];
            let mut network = HashSet::new();
            while let Some(next) = boundary.pop() {
                network.insert(next);
                for direction in self.cells[next].connects_in_directions(ConnectionType::Metabolic)
                {
                    boundary.push(self.cell_in_direction(next, direction));
                }
            }
            if network.len() > 1 {
                self.metabolic_connections.push(network);
                self.metabolic_connections
                    .last()
                    .expect("last value to exist")
            } else {
                &network
            }
        }
    }

    fn public_to_internal_location((x, y): (usize, usize)) -> usize {
        x + y * WIDTH
    }

    fn cell_in_direction(&self, cell: usize, direction: Direction) -> usize {
        sides_around(cell)[direction as usize]
    }

    pub fn track(&mut self, loc: (usize, usize)) {
        self.tracked_cells
            .push(World::public_to_internal_location(loc));
    }
}

impl Index<(usize, usize)> for World {
    type Output = Cell;
    fn index(&self, (x, y): (usize, usize)) -> &Self::Output {
        &self.cells[World::public_to_internal_location((x, y))]
    }
}

impl IndexMut<(usize, usize)> for World {
    fn index_mut(&mut self, (x, y): (usize, usize)) -> &mut Self::Output {
        &mut self.cells[World::public_to_internal_location((x, y))]
    }
}
