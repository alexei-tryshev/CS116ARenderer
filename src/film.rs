use image::{Rgb, RgbImage};

pub struct Film {
	pub width: u32,
	pub height: u32,
	image: RgbImage,
}

impl Film {

    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            image: RgbImage::new(width, height),
        }
    }

    pub fn set_pixel(&mut self, x: u32, y: u32, color: [u8; 3]) {
        if x < self.width && y < self.height {
            self.image.put_pixel(x, y, Rgb(color));
        }
    }

    pub fn get_pixel(&self, x: u32, y: u32) -> [u8; 3] {
        if x < self.width && y < self.height {
            self.image.get_pixel(x, y).0
        } else {
            [0, 0, 0]
        }
    }

    pub fn save_to_png(&self, filename: &str) -> Result<(), image::ImageError> {
        self.image.save(filename)
    }
}
#[cfg(test)]
mod tests {
	use super::*;
	use std::path::Path;
	#[test]
	fn test_film_set_get_and_save () {
		let mut film = Film::new(100,100);
		let test_color = [200, 100, 56];
		
		film.set_pixel(50, 50, test_color);
		let retreived_color = film.get_pixel(50,50);
		assert_eq!(retreived_color, test_color);
		
		assert_eq!(film.get_pixel(0,0), [0,0,0]);
		
		let filename = "test_output.png";
		assert!(film.save_to_png(filename).is_ok());
        assert!(Path::new(filename).exists());
		
		let _ = std::fs::remove_file(filename);
	}
	
}