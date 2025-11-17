use sfml;

use std::io::{self, Read};

use sfml::graphics::{Color, RectangleShape, RenderTarget, RenderWindow, Shape, Transformable};
use sfml::system::Vector2f;
use sfml::window::{Event, Key, Style, VideoMode};

const EMPTY: i32 = 0;
const CONDUCTOR: i32 = 1;
const HEAD: i32 = 2;
const TAIL: i32 = 3;

const WIDTH: u32 = 1000;
const HEIGHT: u32 = 800;
const SIZE: u32 = 20;

fn number_of_neighborhood(vec: &Vec<Vec<i32>>, x: usize, y: usize) -> i32 {
    let mut n = 0;

    for i in -1..=1 as i32 {
        if y == 0 {
            break;
        }

        let xi = x as i32 + i;
        if xi < 0 || xi >= vec[y - 1].len() as i32 {
            continue;
        }

        if vec[y - 1][xi as usize] == HEAD {
            n += 1;
        }
    }

    for i in -1..=1 as i32 {
        if y + 1 >= vec.len() {
            break;
        }

        let xi = x as i32 + i;
        if xi < 0 || xi >= vec[y + 1].len() as i32 {
            continue;
        }

        if vec[y + 1][xi as usize] == HEAD {
            n += 1;
        }
    }

    if x != 0 {
        if vec[y][x - 1] == HEAD {
            n += 1;
        }
    }

    if x + 1 != vec[y].len() {
        if vec[y][x + 1] == HEAD {
            n += 1;
        }
    }

    n
}

fn read_from_stdin() -> Vec<Vec<i32>> {
    let mut buffer = String::new();
    io::stdin()
        .read_to_string(&mut buffer)
        .expect("Can not read from stdin");

    let mut vec = vec![vec![EMPTY; 0]];
    let mut y = 0;

    for (_i, c) in buffer.chars().enumerate() {
        if c == '\n' {
            vec.push(Vec::new());
            y += 1;
            continue;
        }

        let field = match c {
            'E' => HEAD,
            'Q' => TAIL,
            '#' => CONDUCTOR,
            ' ' => EMPTY,
            '.' => EMPTY,
            _ => EMPTY,
        };
        vec[y].push(field);
    }

    vec
}

fn calculate_next_gen(vec: &Vec<Vec<i32>>) -> Vec<Vec<i32>> {
    let mut vec_new: Vec<Vec<i32>> = Vec::with_capacity(vec.len());
    for (y, row) in vec.iter().enumerate() {
        let mut vec_row: Vec<i32> = Vec::new();
        for (x, field) in row.iter().enumerate() {
            match *field {
                HEAD => vec_row.push(TAIL),
                TAIL => vec_row.push(CONDUCTOR),
                EMPTY => vec_row.push(EMPTY),
                CONDUCTOR => {
                    let n = number_of_neighborhood(&vec, x, y);
                    if n == 1 || n == 2 {
                        vec_row.push(HEAD);
                    } else {
                        vec_row.push(CONDUCTOR);
                    }
                }
                _ => {}
            }
        }
        vec_new.push(vec_row);
    }

    vec_new
}

fn calculate_rectangels(vec: &Vec<Vec<i32>>) -> Vec<RectangleShape<'_>> {
    let mut vec_shape: Vec<RectangleShape> = Vec::new();

    for (y, row) in vec.iter().enumerate() {
        for (x, field) in row.iter().enumerate() {
            let i = SIZE * x as u32;
            let j = SIZE * y as u32;

            let mut rectangle = RectangleShape::with_size(Vector2f::new(SIZE as f32, SIZE as f32));
            rectangle.set_position(Vector2f::new(i as f32, j as f32));
            rectangle.set_outline_thickness(1.);
            rectangle.set_outline_color(Color::GREEN);

            match *field {
                EMPTY => rectangle.set_fill_color(Color::BLACK),
                CONDUCTOR => rectangle.set_fill_color(Color::YELLOW),
                HEAD => rectangle.set_fill_color(Color::BLUE),
                TAIL => rectangle.set_fill_color(Color::RED),
                _ => {}
            }
            vec_shape.push(rectangle);
        }
    }

    vec_shape
}

fn main() {
    let desktop = VideoMode::desktop_mode();
    let mut render_window = RenderWindow::new(
        VideoMode::new(WIDTH, HEIGHT, desktop.bits_per_pixel),
        "WireWorld",
        Style::CLOSE,
        &Default::default(),
    )
    .unwrap();
    render_window.set_framerate_limit(3);

    let mut vec = read_from_stdin();

    while render_window.is_open() {
        while let Some(event) = render_window.poll_event() {
            match event {
                Event::Closed
                | Event::KeyPressed {
                    code: Key::Escape, ..
                } => render_window.close(),
                _ => {}
            }
        }

        render_window.clear(Color::BLACK);
        vec = calculate_next_gen(&vec);
        for shape in calculate_rectangels(&vec) {
            render_window.draw(&shape);
        }

        render_window.display();
    }
}
