**Clone Instructions**

git clone "https://github.com/alexei-tryshev/CS116ARenderer.git" gemstone-renderer
cd gemstone-renderer

cargo fmt -- --check
cargo build --release
cargo test

Ensure all tests pass before running the renderer.

cargo run --release

Generated files in the renders folder.


**Lecture References**

This project builds on the CS 116A Lecture 10: Refraction lecture.
- index of refraction and transparent materials (slide 5-7, 23-24): material.rs, main.rs
- snell's law and refraction (slide 8, 11-13) render.rs --> refraction_direction()
- enter/exit material (slide 9-10) render.rs --> trace_ray()
- fresnel reflection (slide 14-16) render.rs --> schlick()
- total internal reflection (slide 18-19) render.rs --> refraction_direction()
- recursive ray-tracing (slide 20-22) render.rs --> trace_ray()
- artifact prevention (slide 25) render.rs --> EPSILON
- procedural gemstone gemoetry (project extension) --> gemstone.rs
- beer-lambert absorption (project extension) --> material.rs, render.rs --> beer-lambert
- diamond, sapphire, emerald materials (project extension) --> main.rs

**5-minute explanation video**



**3 Academic References**

1. Whitted, T. “An Improved Illumination Model for Shaded Display.” Communications of the ACM, 1980.  
2. Schlick, C. “An Inexpensive BRDF Model for Physically-Based Rendering.” Computer Graphics Forum, 1994.  
3. Guy, S., and Soler, C. “Graphics Gems Revisited: Fast and Physically-Based Rendering of Gemstones.” ACM Transactions on Graphics, 2004.

