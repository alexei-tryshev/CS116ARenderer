use glam::{Vec2, Vec3};

#[derive(Clone, Debug)]
pub struct Texture {
    pub w: usize,
    pub h: usize,
    pub texels: Vec<Vec3>, 
}

impl Texture {
    pub fn load(filename: &str) -> Result<Self, String> {
        let img = image::open(filename)
            .map_err(|e| format!("Could not load the texture"))?
            .to_rgb8();

        let (w, h) = img.dimensions();
        let mut texels = Vec::with_capacity((w * h) as usize);

        for pixel in img.pixels() {
            let r = pixel[0] as f32 / 255.0;
            let g = pixel[1] as f32 / 255.0;
            let b = pixel[2] as f32 / 255.0;
            texels.push(Vec3::new(r, g, b));
        }

        Ok(Self {
            w: w as usize,
            h: h as usize,
            texels,
        })
    }

    pub fn make_procedural<F>(w: usize, h: usize, f: F) -> Self
    where
        F: Fn(f32, f32) -> Vec3,
    {
        let mut texels = Vec::with_capacity(w * h);
        for j in 0..h {
            for i in 0..w {
                let u = (i as f32 + 0.5) / w as f32;
                let v = (j as f32 + 0.5) / h as f32;
                texels.push(f(u, v));
            }
        }
        Self { w, h, texels }
    }

    pub fn texel(&self, x: i32, y: i32) -> Vec3 {

        let x = x.rem_euclid(self.w as i32) as usize;
        let y = y.rem_euclid(self.h as i32) as usize;
        self.texels[y * self.w + x]
    }

    pub fn sample_nearest(&self, uv: Vec2) -> Vec3 {
        self.texel(
            (uv.x * self.w as f32).floor() as i32,
            (uv.y * self.h as f32).floor() as i32,
        )
    }

    pub fn sample_bilinear(&self, uv: Vec2) -> Vec3 {
        let (x, y) = (uv.x * self.w as f32 - 0.5, uv.y * self.h as f32 - 0.5);
        let (s, t) = (x - x.floor(), y - y.floor());
        let (i, j) = (x.floor() as i32, y.floor() as i32);
        let top = self.texel(i, j).lerp(self.texel(i + 1, j), s);
        let bot = self.texel(i, j + 1).lerp(self.texel(i + 1, j + 1), s);
        top.lerp(bot, t)
    }

    pub fn sample(&self, uv: Vec2) -> Vec3 {
        self.sample_bilinear(uv)
    }
}