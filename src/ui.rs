use crate::game::{Board, Mark};
use raylib::prelude::*;

pub struct Grid {
    x: i32,
    y: i32,
    cell_size: i32,
}

impl Grid {
    pub fn new(x: i32, y: i32, cell_size: i32) -> Self {
        Self {
            x: x,
            y: y,
            cell_size: cell_size,
        }
    }

    pub fn draw(&self, d: &mut RaylibDrawHandle) {
        let total = self.cell_size * 3;

        for i in 1..3 {
            let offset = self.cell_size * i;
            d.draw_line(
                self.x + offset,
                self.y,
                self.x + offset,
                self.y + total,
                Color::BLACK,
            );

            d.draw_line(
                self.x,
                self.y + offset,
                self.x + total,
                self.y + offset,
                Color::BLACK,
            );
        }
    }
    pub fn cell_at(&self, mouse_x: f32, mouse_y: f32) -> Option<(usize, usize)> {
        let col = ((mouse_x as i32 - self.x) / self.cell_size) as usize;
        let row = ((mouse_y as i32 - self.y) / self.cell_size) as usize;

        if col < 3 && row < 3 {
            println!("Clicked at col: {col} | row: {row}");
            Some((row, col))
        } else {
            None
        }
    }
}

pub fn draw_o(d: &mut RaylibDrawHandle, row: usize, col: usize, x: i32, y: i32, cell_size: i32) {
    let center_x = x + (col as i32) * cell_size + cell_size / 2;
    let center_y = y + (row as i32) * cell_size + cell_size / 2;

    d.draw_circle_lines(center_x, center_y, cell_size as f32 * 0.3, Color::BLUE);
}

pub fn draw_x(d: &mut RaylibDrawHandle, row: usize, col: usize, x: i32, y: i32, cell_size: i32) {
    let padding = cell_size / 4;

    let x0 = x + (col as i32) * cell_size;
    let y0 = y + (row as i32) * cell_size;

    d.draw_line(
        x0 + padding,
        y0 + padding,
        x0 + cell_size - padding,
        y0 + cell_size - padding,
        Color::RED,
    );
    d.draw_line(
        x0 + cell_size - padding,
        y0 + padding,
        x0 + padding,
        y0 + cell_size - padding,
        Color::RED,
    );
}

pub fn render(board: &Board, grid: &Grid, d: &mut RaylibDrawHandle) {
    grid.draw(d);

    for row in 0..3 {
        for col in 0..3 {
            match board.cells[row][col] {
                Some(Mark::O) => draw_o(d, row, col, grid.x, grid.y, grid.cell_size),
                Some(Mark::X) => draw_x(d, row, col, grid.x, grid.y, grid.cell_size),
                None => {}
            }
        }
    }
}

pub fn get_click(d: &RaylibDrawHandle, grid: &Grid) -> Option<(usize, usize)> {
    if d.is_mouse_button_pressed(MouseButton::MOUSE_BUTTON_LEFT) {
        let mouse = d.get_mouse_position();
        grid.cell_at(mouse.x, mouse.y)
    } else {
        None
    }
}
