//! Draws the plug-in's real scene with the player's real renderer.

use popamp_plugin_spectrum::{scene_json, Style};
use popamp_visual::{wgpu, Frame, Gpu, Renderer, Scene, SPECTRUM_LEN, WAVE_LEN};

const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
const SIZE: u32 = 256;
/// Boxes are tried in a big window, where a box is 12.8 pixels.
const BIG: u32 = 1024;
const DT: f32 = 1.0 / 60.0;
const WAVE: [f32; WAVE_LEN] = [0.0; WAVE_LEN];
const SILENCE: [f32; SPECTRUM_LEN] = [0.0; SPECTRUM_LEN];
const HALF: [f32; SPECTRUM_LEN] = [0.5; SPECTRUM_LEN];
/// In the middle of a bar, inside the lower half of the window.
const IN_A_BAR: (u32, u32) = (130, 200);

struct Stage {
    gpu: Gpu,
    renderer: Renderer,
    output: wgpu::Texture,
    size: u32,
}

impl Stage {
    /// No GPU at all (a bare build machine) skips the test with a note.
    fn new() -> Option<Stage> {
        Stage::of(Style::Lines, SIZE)
    }

    fn of(style: Style, size: u32) -> Option<Stage> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let gpu = match Gpu::new(&instance, None) {
            Ok(gpu) => gpu,
            Err(e) => {
                eprintln!("skipped: {e}");
                return None;
            }
        };
        let scene = Scene::parse(scene_json(style).as_bytes()).unwrap();
        let renderer = Renderer::new(&gpu, scene, FORMAT, (size, size)).unwrap();
        let output = gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: extent(size),
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        Some(Stage { gpu, renderer, output, size })
    }

    fn draw(&mut self, spectrum: &[f32; SPECTRUM_LEN], frames: usize) {
        let view = self.output.create_view(&Default::default());
        for _ in 0..frames {
            let frame = Frame { time: 1.0, dt: DT, wave: &WAVE, spectrum, data: &[] };
            self.renderer.draw(&self.gpu, &view, &frame).unwrap();
        }
    }

    /// The brightest colour channel of a pixel.
    fn brightness(&self, (x, y): (u32, u32)) -> u8 {
        let bytes_per_row = self.size * 4;
        let buffer = self.gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: u64::from(bytes_per_row * self.size),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = self.gpu.device.create_command_encoder(&Default::default());
        let layout = wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(bytes_per_row), rows_per_image: None };
        encoder.copy_texture_to_buffer(
            self.output.as_image_copy(),
            wgpu::TexelCopyBufferInfo { buffer: &buffer, layout },
            extent(self.size),
        );
        self.gpu.queue.submit([encoder.finish()]);
        buffer.slice(..).map_async(wgpu::MapMode::Read, |r| r.unwrap());
        self.gpu.device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
        let bytes = buffer.slice(..).get_mapped_range().unwrap();
        let at = (y * bytes_per_row + x * 4) as usize;
        bytes[at..at + 3].iter().copied().max().unwrap()
    }
}

fn extent(size: u32) -> wgpu::Extent3d {
    wgpu::Extent3d { width: size, height: size, depth_or_array_layers: 1 }
}

#[test]
fn the_player_accepts_the_scene_of_either_style() {
    Scene::parse(scene_json(Style::Lines).as_bytes()).unwrap();
    Scene::parse(scene_json(Style::Boxes).as_bytes()).unwrap();
}

#[test]
fn the_setting_picks_the_style_and_anything_else_means_lines() {
    assert_eq!(Style::from_setting(Some("Boxes")), Style::Boxes);
    assert_eq!(Style::from_setting(Some("Lines")), Style::Lines);
    assert_eq!(Style::from_setting(Some("boxes?")), Style::Lines);
    assert_eq!(Style::from_setting(None), Style::Lines);
}

#[test]
fn silence_draws_nothing() {
    let Some(mut stage) = Stage::new() else { return };
    stage.draw(&SILENCE, 3);
    assert_eq!(stage.brightness(IN_A_BAR), 0);
}

#[test]
fn sound_lights_its_bar_up_to_its_level() {
    let Some(mut stage) = Stage::new() else { return };
    stage.draw(&HALF, 1);
    assert!(stage.brightness(IN_A_BAR) > 100, "the bar is dark");
    assert_eq!(stage.brightness((130, 60)), 0, "the upper half should be empty at level 0.5");
}

#[test]
fn a_bar_leaves_a_trail_that_dies_away() {
    let Some(mut stage) = Stage::new() else { return };
    stage.draw(&HALF, 1);
    let lit = stage.brightness(IN_A_BAR);
    stage.draw(&SILENCE, 1);
    let trail = stage.brightness(IN_A_BAR);
    assert!(trail > 0 && trail < lit, "after one silent frame: {trail}, the bar was {lit}");
    stage.draw(&SILENCE, 300);
    assert_eq!(stage.brightness(IN_A_BAR), 0, "still lit after 5 s of silence");
}

// In the big window a column is 16 pixels: the bar 12.8 of them, centred
// (from 1.6 to 14.4), and each box as tall, with 3.2 pixels between boxes.
// Bar 8 runs from x 129.6 to 142.4; its first box from the bottom (y 1024)
// up to 1011.2, the next from 1008 up to 995.2.

#[test]
fn boxes_are_cut_by_gaps_as_wide_as_the_gaps_between_bars() {
    let Some(mut stage) = Stage::of(Style::Boxes, BIG) else { return };
    stage.draw(&HALF, 1);
    assert!(stage.brightness((136, 1017)) > 100, "the first box is dark");
    assert_eq!(stage.brightness((136, 1009)), 0, "the gap above the first box should be dark");
    assert!(stage.brightness((136, 1001)) > 100, "the second box is dark");
    assert_eq!(stage.brightness((143, 1017)), 0, "the gap between bars should be dark");
}

#[test]
fn a_box_has_rounded_corners() {
    let Some(mut stage) = Stage::of(Style::Boxes, BIG) else { return };
    stage.draw(&HALF, 1);
    // The same distance in from the side, at the bottom and at mid-height.
    let (corner, side) = (stage.brightness((130, 1023)), stage.brightness((130, 1017)));
    assert!(side > 100, "the left side of the box is dark");
    assert!(corner < side / 2, "the bottom left corner is square: {corner}, the side {side}");
}

#[test]
fn boxes_rise_to_the_level_and_no_higher() {
    let Some(mut stage) = Stage::of(Style::Boxes, BIG) else { return };
    stage.draw(&HALF, 1);
    assert!(stage.brightness((136, 600)) > 0, "nothing just below the middle");
    assert_eq!(stage.brightness((136, 400)), 0, "the upper half should be empty at level 0.5");
}

#[test]
fn the_trail_does_not_fill_the_gaps_between_lit_boxes() {
    let Some(mut stage) = Stage::of(Style::Boxes, BIG) else { return };
    stage.draw(&HALF, 30);
    assert_eq!(stage.brightness((136, 1009)), 0, "the gap above the first box should stay dark");
}
