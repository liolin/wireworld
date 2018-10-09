extern crate sfml;

use std::io::{self, Read};

use sfml::graphics::{RenderWindow, RenderTarget, Color, RectangleShape, Transformable, Shape};
use sfml::window::{VideoMode, Style, Event, Key};
use sfml::system::Vector2f;

const EMPTY: i32 = 0;
const CONDUCTOR: i32 = 1;
const HEAD: i32 = 2;
const TAIL: i32 = 3;

const SIZE: i32 = 30;

fn number_of_neighborhood(vec: &Vec<Vec<i32>>, x: usize, y: usize) -> i32 {
    let mut n = 0;

    // up
    for i in -1..=1 as i32 {
        if y == 0 {
            break;
        }

        let xi = x as i32 + i;
        if xi < 0 || xi >= vec[y-1].len() as i32 {
            continue;
        }

        if vec[y-1][xi as usize] == HEAD {
            n += 1;
        }
    }

    // down
    for i in -1..=1 as i32 {
        if y + 1 >= vec.len() {
            break;
        }

        let xi = x as i32 + i;
        if xi < 0 || xi >= vec[y+1].len() as i32 {
            continue;
        }

        if vec[y+1][xi as usize] == HEAD {
            n += 1;
        }
    }

    // same
    if x != 0 {
        if vec[y][x-1] == HEAD {
            n += 1;
        }
    }

    // same
    if x+1 != vec[y].len() {
        if vec[y][x+1] == HEAD {
            n += 1;
        }
    }

    n
}

fn read_from_stdin() -> Vec<Vec<i32>> {
    let mut buffer = String::new();
    io::stdin().read_to_string(&mut buffer)
        .expect("Can not read from stdin");

    let mut vec: Vec<Vec<i32>> = Vec::new();
    vec.push(Vec::new());
    let mut sy = 0;

    for (_i, c) in buffer.chars().enumerate() {
        let mut field = 0;
        if c == '\n' {
            vec.push(Vec::new());
            sy += 1;
            continue;
        }

        if c == ' ' {
            field = EMPTY;
        }
        else if c == '=' {
            field = CONDUCTOR;
        } else if c == '@' {
            field = HEAD;
        } else if c == '#' {
            field = TAIL;
        }
        vec[sy].push(field);
    }

    return vec;
}

fn calculate_next_gen(vec: &Vec<Vec<i32>>) -> Vec<Vec<i32>> {
    let mut vec_new: Vec<Vec<i32>> = Vec::with_capacity(vec.len());
    for (y, row) in vec.iter().enumerate() {
        let mut vec_row: Vec<i32> = Vec::new();
        for (x, field) in row.iter().enumerate() {
            if *field == HEAD {
                vec_row.push(TAIL);
            }
            else if *field == TAIL {
                vec_row.push(CONDUCTOR);
            }
            else if *field == EMPTY {
                vec_row.push(EMPTY);
            }
            else if *field == CONDUCTOR {
                let n = number_of_neighborhood(&vec, x, y);
                if n == 1 || n == 2 {
                    vec_row.push(HEAD);
                } else {
                    vec_row.push(CONDUCTOR);
                }
            }
        }
        vec_new.push(vec_row);
    }

    return vec_new;
}

fn main() {
    let desktop = VideoMode::desktop_mode();
    let mut render_window = RenderWindow::new(
        VideoMode::new(800, 600, desktop.bits_per_pixel),
        "WireWorld",
        Style::CLOSE,
        &Default::default()
    );
    render_window.set_framerate_limit(3);

    let mut vec = read_from_stdin();
    // event loop
    while render_window.is_open() {
        while let Some(event) = render_window.poll_event() {
            match event {
                Event::Closed | Event::KeyPressed { code: Key::Escape, .. } => render_window.close(),
                _ => { /* Do nothing */ }
            }
        }

        vec = calculate_next_gen(&vec);
        render_window.clear(&Color::BLACK);

        for (y, row) in vec.iter().enumerate() {
            for (x, field) in row.iter().enumerate() {
                let i = SIZE+(SIZE*x as i32);
                let j = SIZE+(SIZE*y as i32);
                let mut rectangle = RectangleShape::with_size(Vector2f::new(SIZE as f32, SIZE as f32));
                rectangle.set_position(Vector2f::new(i as f32, j as f32));
                rectangle.set_outline_thickness(1.);
                rectangle.set_outline_color(&Color::GREEN);

                if *field == EMPTY {
                    rectangle.set_fill_color(&Color::BLACK);
                } else if *field == CONDUCTOR {
                    rectangle.set_fill_color(&Color::YELLOW);
                } else if *field == HEAD {
                    rectangle.set_fill_color(&Color::BLUE);
                } else if *field == TAIL {
                    rectangle.set_fill_color(&Color::RED);
                }
                render_window.draw(&rectangle);
            }
        }

        render_window.display();
    }
}
