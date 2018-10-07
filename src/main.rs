extern crate termion;

use std::{thread, time};

const EMPTY: i32 = 0;
const CONDUCTOR: i32 = 1;
const HEAD: i32 = 2;
const TAIL: i32 = 3;

const CHARS: [char; 4] = [' ', '=', '@', '#'];

fn show(vec: &Vec<Vec<i32>>) {
    println!("{}{}", termion::clear::All, termion::cursor::Goto(1, 10));
    for (y, row) in vec.iter().enumerate() {
        for (x, field) in row.iter().enumerate() {
            let i = x+1;
            let j = 10+y;
            println!("{}{}", termion::cursor::Goto(i as u16, j as u16), CHARS[*field as usize]);
        }
    }
    println!("\n");
}

fn number_of_neighborhood(vec: &Vec<Vec<i32>>, x: usize, y: usize) -> i32 {
    let mut n = 0;

    for i in -1..1 as i32 {
        if y == 0 {
            break;
        }

        if x == 0 || x + 1 >= vec[y].len() {
            continue
        }

        let xi = x as i32 +i;
        if vec[y-1][xi as usize] == HEAD {
            n += 1;
        }
    }

    for i in -1..1 as i32 {
        if y + 1 >= vec.len() {
            break;
        }

        if x == 0 || x + 1 >= vec[y].len() {
            continue
        }

        let xi = x as i32 +i;
        if vec[y+1][xi as usize] == HEAD {
            n += 1;
        }
    }

    if x != 0 {
        if vec[y][x-1] == HEAD {
            n += 1;
        }
    }

    if x+1 != vec[y].len() {
        if vec[y][x+1] == HEAD {
            n += 1;
        }
    }
    
    n
}

fn main() {
    let mut vec = vec!(
        vec!(
            EMPTY, EMPTY, EMPTY, EMPTY, EMPTY, EMPTY, CONDUCTOR, CONDUCTOR, EMPTY, EMPTY, EMPTY, EMPTY, EMPTY, EMPTY
        ),
        vec!(
            TAIL, HEAD, CONDUCTOR, CONDUCTOR, CONDUCTOR, CONDUCTOR, CONDUCTOR, EMPTY, CONDUCTOR, CONDUCTOR, CONDUCTOR, CONDUCTOR, CONDUCTOR, CONDUCTOR
        ),
        vec!(
            EMPTY, EMPTY, EMPTY, EMPTY, EMPTY, EMPTY, CONDUCTOR, CONDUCTOR, EMPTY, EMPTY, EMPTY, EMPTY, EMPTY, EMPTY
        )
    );

    //println!("{}", termion::clear::All);
    show(&vec);
    loop {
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
        show(&vec);
        show(&vec_new);
        vec = vec_new;
        thread::sleep(time::Duration::from_millis(1000));
    }
}
