mod vec;
const IMAGE_WIDTH: u32 = 256;
const IMAGE_HEIGHT: u32 = 256;
fn main() {
    print!("P3\n {}  {} \n255\n", IMAGE_WIDTH, IMAGE_HEIGHT);
    for j in 0..IMAGE_HEIGHT {
        for i in 0..IMAGE_WIDTH {
            eprintln!(
                "{} pixels remaining",
                (i + j) as i128 - (IMAGE_HEIGHT + IMAGE_WIDTH) as i128
            );
            let i = i as f64;
            let j = j as f64;
            let r: f64 = i / (IMAGE_WIDTH as f64 - 1.0);
            let g: f64 = j / (IMAGE_WIDTH as f64 - 1.0);
            let b: f64 = 0.0;

            let ir: i32 = (255.999 * r) as i32;
            let ig: i32 = (255.999 * g) as i32;
            let ib: i32 = (255.999 * b) as i32;

            println!("{}  {}  {} \n", ir, ig, ib);
        }
    }
}
