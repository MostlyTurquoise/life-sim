use std::fmt::{Debug, Display};

use bitvec::prelude::*;

use super::Direction;

#[derive(Copy, Clone, PartialEq, Debug)]
pub enum CellType {
    Producer,
    Consumer,
    Bridge,
    Food,
    None,
    Never,
}

impl Display for CellType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}

#[derive(Copy, Clone, PartialEq, Debug)]
pub enum ConnectionType {
    Blank = 12,
    Neural = 8,
    Metabolic = 4,
    Structural = 0,
}

#[derive(Copy, Clone)]
pub struct Cell {
    pub connects: BitArr!(for 16, in u16),
    // 4 bits for blank, neural, metabolic, structural respectively
    pub cell_type: CellType,
    pub energy: i8,
}

impl Debug for Cell {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let blank_connections_formatted = Cell::format_connections(
            &self.connects[(ConnectionType::Blank as usize)..(ConnectionType::Blank as usize + 4)],
        );
        let neural_connections_formatted = Cell::format_connections(
            &self.connects
                [(ConnectionType::Neural as usize)..(ConnectionType::Neural as usize + 4)],
        );
        let metabolic_connections_formatted = Cell::format_connections(
            &self.connects
                [(ConnectionType::Metabolic as usize)..(ConnectionType::Metabolic as usize + 4)],
        );
        let structural_connections_formatted = Cell::format_connections(
            &self.connects
                [(ConnectionType::Structural as usize)..(ConnectionType::Structural as usize + 4)],
        );

        write!(
            f,
            "Cell {{ cell_type:{}, connects:[b{} n{} m{} s{}], energy: {} }}",
            self.cell_type.to_string(),
            blank_connections_formatted,
            neural_connections_formatted,
            metabolic_connections_formatted,
            structural_connections_formatted,
            self.energy,
        )
    }
}

impl Default for Cell {
    fn default() -> Self {
        return Self {
            connects: bitarr![u16, Lsb0; 0; 16],
            cell_type: CellType::None,
            energy: -1,
        };
    }
}

impl Cell {
    pub fn food() -> Self {
        return Self {
            connects: bitarr![u16, Lsb0; 0; 16],
            cell_type: CellType::Food,
            energy: -1,
        };
    }

    pub fn never() -> Self {
        return Self {
            connects: bitarr![u16, Lsb0; 0; 16],
            cell_type: CellType::Never,
            energy: -1,
        };
    }

    pub fn is_connected_to(
        &self,
        other: &Self,
        connection_type: ConnectionType,
        direction: Direction,
    ) -> bool {
        let own_connect = self.connects[connection_type as usize + direction as usize];
        let other_connect =
            other.connects[connection_type as usize + direction.opposite() as usize];
        own_connect && other_connect
    }

    pub fn would_connect(&self, connection_type: ConnectionType, direction: Direction) -> bool {
        self.connects[connection_type as usize + direction as usize]
    }

    pub fn connects_in_directions(
        &self,
        connection_type: ConnectionType,
    ) -> impl Iterator<Item = Direction> + '_ {
        self.connects[(connection_type as usize)..((connection_type as usize) + 4)]
            .iter()
            .enumerate()
            .filter_map(|(i, v)| match *v {
                true => Some(Direction::try_from(i).expect("valid conversion")),
                false => None,
            })
    }

    pub fn new(cell_type: CellType) -> Self {
        Self {
            cell_type,
            connects: bitarr![u16, Lsb0; 0; 16],
            energy: -1,
        }
    }

    pub fn with_energy(mut self, lifetime: i8) -> Self {
        self.energy = lifetime;
        self
    }

    pub fn with_connections(
        mut self,
        direction: Direction,
        connection_type: ConnectionType,
    ) -> Self {
        *self
            .connects
            .get_mut(direction as usize + connection_type as usize)
            .expect("valid index") = true;
        self
    }

    fn format_connections(slice: &BitSlice<u16>) -> String {
        let mut fourbits = bitarr![u16, Lsb0; 0; 4];
        fourbits[12..16].copy_from_bitslice(slice);
        let as_num = fourbits.into_inner()[0];
        String::from(match as_num {
            0b0000 => "·",
            0b0001 => "╶",
            0b0010 => "╴",
            0b0011 => "─",
            0b0100 => "╷",
            0b0101 => "┌",
            0b0110 => "┐",
            0b0111 => "┬",
            0b1000 => "╵",
            0b1001 => "└",
            0b1010 => "┘",
            0b1011 => "┴",
            0b1100 => "│",
            0b1101 => "├",
            0b1110 => "┤",
            0b1111 => "┼",
            _ => panic!("Invalid Slice!"),
        })
    }
}
