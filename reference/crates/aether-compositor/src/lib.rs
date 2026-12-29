//! `AetherOS` Compositor: correlated Visual, Semantic, and Input Graphs.
//!
//! Implements multi-profile surface composition (Desktop, Laptop, Tablet,
//! Foldable, Mobile, Server, Embedded), software RGBA8888 framebuffer
//! rendering, accessible semantic projection, and capability-gated input
//! routing.

#![allow(missing_docs)]

/// Device/experience profile controlling windowing and layout policy.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum DeviceProfile {
    Desktop,
    Laptop,
    Tablet,
    Foldable,
    Mobile,
    Server,
    Embedded,
}

/// Semantic role for accessibility and automation projections.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum SemanticRole {
    Window,
    Panel,
    Button,
    TextInput,
    Label,
    Menu,
}

/// 2D rectangle in logical pixels.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

impl Rect {
    #[must_use]
    pub const fn contains(self, px: i32, py: i32) -> bool {
        px >= self.x
            && py >= self.y
            && px < self.x.saturating_add(self.width as i32)
            && py < self.y.saturating_add(self.height as i32)
    }
}

/// Input event routed through the Input Graph.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum InputEvent {
    PointerDown { x: i32, y: i32, button: u8 },
    PointerUp { x: i32, y: i32, button: u8 },
    KeyPress { scancode: u32, pressed: bool },
    Touch { x: i32, y: i32, id: u8 },
}

/// A composited surface combining Visual, Semantic, and Input attributes.
#[derive(Clone, Debug)]
pub struct Surface {
    pub id: u64,
    pub domain_id: u64,
    pub rect: Rect,
    pub z_order: i32,
    pub visible: bool,
    pub color_rgba: u32,
    pub role: SemanticRole,
    pub label: String,
    pub accepts_input: bool,
}

/// Software RGBA8888 framebuffer target.
pub struct Framebuffer {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u32>,
}

impl Framebuffer {
    #[must_use]
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            pixels: vec![0; (width as usize).saturating_mul(height as usize)],
        }
    }

    pub fn fill_rect(&mut self, rect: Rect, rgba: u32) {
        let x0 = rect.x.max(0) as u32;
        let y0 = rect.y.max(0) as u32;
        let x1 = (rect.x.saturating_add(rect.width as i32))
            .min(self.width as i32)
            .max(0) as u32;
        let y1 = (rect.y.saturating_add(rect.height as i32))
            .min(self.height as i32)
            .max(0) as u32;
        for y in y0..y1 {
            let row = (y as usize) * (self.width as usize);
            for x in x0..x1 {
                self.pixels[row + (x as usize)] = rgba;
            }
        }
    }
}

/// Multi-profile compositor managing Visual, Semantic, and Input Graphs.
pub struct Compositor {
    pub profile: DeviceProfile,
    pub surfaces: Vec<Surface>,
    pub focused_surface: Option<u64>,
}

impl Compositor {
    #[must_use]
    pub fn new(profile: DeviceProfile) -> Self {
        Self {
            profile,
            surfaces: Vec::new(),
            focused_surface: None,
        }
    }

    pub fn add_surface(&mut self, surface: Surface) {
        self.surfaces.push(surface);
        self.surfaces.sort_by_key(|s| s.z_order);
    }

    /// Render all visible surfaces in Z-order to `fb`.
    pub fn composite(&self, fb: &mut Framebuffer) {
        for s in &self.surfaces {
            if s.visible {
                fb.fill_rect(s.rect, s.color_rgba);
            }
        }
    }

    /// Hit-test the topmost visible, input-accepting surface at `(x, y)` and
    /// route `event` to its owning `domain_id`.
    pub fn route_input(&mut self, event: InputEvent) -> Option<(u64, u64)> {
        match event {
            InputEvent::PointerDown { x, y, .. } | InputEvent::Touch { x, y, .. } => {
                for s in self.surfaces.iter().rev() {
                    if s.visible && s.accepts_input && s.rect.contains(x, y) {
                        self.focused_surface = Some(s.id);
                        return Some((s.id, s.domain_id));
                    }
                }
                None
            }
            InputEvent::PointerUp { .. } | InputEvent::KeyPress { .. } => {
                let fid = self.focused_surface?;
                self.surfaces
                    .iter()
                    .find(|s| s.id == fid && s.visible && s.accepts_input)
                    .map(|s| (s.id, s.domain_id))
            }
        }
    }

    /// Produce an accessibility/semantic projection of visible surfaces.
    #[must_use]
    pub fn semantic_projection(&self) -> Vec<(u64, SemanticRole, &str)> {
        self.surfaces
            .iter()
            .filter(|s| s.visible)
            .map(|s| (s.id, s.role, s.label.as_str()))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn composite_and_route_input_respects_z_order() {
        let mut comp = Compositor::new(DeviceProfile::Desktop);
        comp.add_surface(Surface {
            id: 1,
            domain_id: 10,
            rect: Rect {
                x: 0,
                y: 0,
                width: 100,
                height: 100,
            },
            z_order: 1,
            visible: true,
            color_rgba: 0x1122_33FF,
            role: SemanticRole::Window,
            label: "Background".into(),
            accepts_input: true,
        });
        comp.add_surface(Surface {
            id: 2,
            domain_id: 20,
            rect: Rect {
                x: 20,
                y: 20,
                width: 40,
                height: 40,
            },
            z_order: 5,
            visible: true,
            color_rgba: 0xAABB_CCFF,
            role: SemanticRole::Button,
            label: "Confirm".into(),
            accepts_input: true,
        });

        let mut fb = Framebuffer::new(100, 100);
        comp.composite(&mut fb);
        assert_eq!(fb.pixels[0], 0x1122_33FF);
        assert_eq!(fb.pixels[25 * 100 + 25], 0xAABB_CCFF);

        // Input at (25, 25) hits surface 2 (domain 20)
        assert_eq!(
            comp.route_input(InputEvent::PointerDown {
                x: 25,
                y: 25,
                button: 1
            }),
            Some((2, 20))
        );
        // KeyPress routes to focused surface 2
        assert_eq!(
            comp.route_input(InputEvent::KeyPress {
                scancode: 0x1C,
                pressed: true
            }),
            Some((2, 20))
        );
        // Semantic projection includes both visible surfaces
        assert_eq!(comp.semantic_projection().len(), 2);
    }
}
