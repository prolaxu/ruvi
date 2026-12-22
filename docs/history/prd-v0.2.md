> **History.** This is the original plan for rui (v0.2), kept for reference. Much of its syntax has changed (`<tokens>`, `<state>`, `{var}` are now `<style>`, Rust stores and `{{ }}`). For how rui works today, see the [guide](../guide.md) and the [architecture](../architecture.md).

# Product Requirements Document (PRD): AOT-Compiled Rust + `wgpu` UI Library

**Document Status:** Draft v0.2  
**Target Platform:** Linux (X11 & Wayland)  
**Core Stack:** Rust, `build.rs` (AOT Codegen), `winit`, `wgpu` (Vulkan/GLES), WGSL SDF Shader, `glyphon`

---

## 1. Overview & Vision

Build a lightweight, native, GPU-accelerated UI library for Linux that lets developers declare interfaces using a readable **`.rui` (Rust UI)** XML schema with HTML/CSS-like styling, reusable design tokens, and built-in reactive state bindings.

Instead of parsing markup, cascading stylesheets, or diffing a Virtual DOM at runtime, a compile-time code generator (`build.rs`) transforms the schema directly into static, strongly typed Rust structs, flat GPU instance arrays, and O(1) reactive setters.

**Core Value Proposition:** Web-like declarative authoring with **zero runtime parsing overhead**, minimal binary size, and 120+ FPS GPU rendering via a single instanced Signed Distance Field (SDF) shader.

---

## 2. Goals & Non-Goals

### Goals (v0.2 Scope)

- **Compile-Time Compilation:** Parse `.rui` schema files at build time via `build.rs` and emit `generated_ui.rs`. Zero XML/CSS parser dependencies in the final binary.
- **Readable Styling & Tokens:** Support `<tokens>` (`<color>`, `<gradient>`, `<shadow>`) and `<styles>` (`<class>`) with `$token` references and CSS-like shorthands, resolved completely at compile time.
- **Box Model Support:** Fixed/flexible sizing, `margin`, `padding`, `gap`, `radius`, and `<row>`/`<col>` stacking.
- **GPU Rendering:** Single-draw-call instanced rendering of rounded boxes, linear gradients, and soft drop shadows using a WGSL SDF fragment shader on `wgpu` (Vulkan backend on Linux, with GLES fallback).
- **In-Built State Management:** Support `<state>` variables bound via `{var_name}` directly in `.rui`. Codegen emits a `UiState` struct with typed setters that patch exact array indices in O(1) time and flip dirty flags.
- **Compile-Time Validation:** Fail the Cargo build with clear error messages on invalid hex colors, undefined `$token` or `{var}` references, unknown attributes, or malformed schema syntax.

### Non-Goals (Out of Scope for v0.2)

- Full HTML5/CSS3 specification compliance (no DOM scripting, no media queries, no runtime CSS cascade).
- Rich text editing, IME (CJK input), right-to-left (RTL) shaping, or accessibility (AT-SPI) bridges.
- Mobile (Android/iOS) or web (WASM) targets.
- Complex animations, transitions, or hot-reloading (planned for future iterations).

---

## 3. Target User & Use Cases

- **Primary User:** Systems and full-stack developers building fast, minimal Linux desktop utilities, dashboards, or developer tools who want declarative UI without Electron/WebView bloat.
- **Key Use Cases:**
  1. Lightweight system monitors and real-time dashboards with card-based layouts (gradients, soft shadows).
  2. Static or semi-static control panels and settings windows.
  3. Educational reference for AOT UI compilation, zero-overhead reactivity, and SDF shader rendering.

---

## 4. Technical Architecture

### 4.1 Compilation Pipeline

```text
app.rui (Schema: state, tokens, styles, layout tree)
   │
   ▼  [build.rs — roxmltree in build-dependencies]
AST Parsing, Validation & Token/Class Merging
   │
   ▼  [Code Generator]
target/.../out/generated_ui.rs (STATIC_BOXES, indices, UiState + O(1) setters)
   │
   ▼  [rustc]
Native Linux Binary (winit + wgpu + box.wgsl + glyphon)
```

### 4.2 Core Dependencies

| Crate       | Section                | Purpose                                                              |
| :---------- | :--------------------- | :------------------------------------------------------------------- |
| `roxmltree` | `[build-dependencies]` | Parse `.rui` schema at compile time (never linked into final binary) |
| `winit`     | `[dependencies]`       | Linux window creation (X11/Wayland) and event loop                   |
| `wgpu`      | `[dependencies]`       | Modern cross-API GPU abstraction (Vulkan on Linux)                   |
| `bytemuck`  | `[dependencies]`       | Safe zero-copy casting of `BoxInstance` structs to GPU bytes         |
| `pollster`  | `[dependencies]`       | Lightweight blocking executor for `wgpu` async initialization        |
| `glyphon`   | `[dependencies]`       | GPU-accelerated colored text rendering inside the `wgpu` render pass |

---

## 5. Schema Specification (`.rui`)

### 5.1 Supported Sections & Tags

- **`<ui>` (Root):** `width`, `height`, `bg` (hex `#RRGGBB` or `#RRGGBBAA`).
- **`<state>`:** Declares typed reactive variables via `<var name="..." type="f32|string|color|bool" default="..." />`.
- **`<tokens>`:** Reusable design tokens resolved at compile time:
  - `<color name="..." value="#hex" />`
  - `<gradient name="..." from="#c1" to="#c2" dir="vertical" />`
  - `<shadow name="..." x="..." y="..." blur="..." color="#hex" />`
- **`<styles>`:** Reusable style classes merged at compile time via `<class name="..." ... />`.
- **Layout & Elements:**
  - `<row>` / `<col>`: Stack containers (`gap`, `padding`, `margin`).
  - `<box>`: Visual container (`id`, `class`, `width`, `height`, `margin`, `padding`, `radius`, `bg`, `shadow`).
  - `<text>`: Leaf text node (`id`, `size`, `color`, inner text or `{state_var}`).

### 5.2 Supported Attribute Shorthands

- **`margin` / `padding`:** `all` | `vertical horizontal` | `top right bottom left`
- **`bg`:** `#hex` | `$token` | `linear(#c1, #c2)` | `{state_var}`
- **`shadow`:** `x y blur #color` | `$token` | `none`
- **`color`:** `#hex` | `$token` | `{state_var}`

### 5.3 Example `app.rui`

```xml
<ui width="900" height="600" bg="#0f172a">
    <state>
        <var name="cpu_usage" type="f32" default="18.0" />
        <var name="status_text" type="string" default="System Healthy" />
        <var name="alert_color" type="color" default="#22c55e" />
    </state>

    <tokens>
        <color name="surface" value="#1e293b" />
        <color name="text-main" value="#f8fafc" />
        <gradient name="brand" from="#4f46e5" to="#7c3aed" dir="vertical" />
        <shadow name="card-lg" x="0" y="10" blur="28" color="#00000066" />
    </tokens>

    <styles>
        <class name="card" padding="24" radius="16" bg="$surface" shadow="$card-lg" gap="12" />
    </styles>

    <col padding="32" gap="24">
        <text size="28" color="$text-main">Dashboard</text>

        <box id="status_card" class="card" width="320">
            <text id="status_label" size="20" color="{alert_color}">{status_text}</text>
            <box id="bar_bg" width="200" height="8" radius="4" bg="#334155">
                <box id="bar_fill" width="{cpu_usage}" height="8" radius="4" bg="{alert_color}" />
            </box>
        </box>
    </col>
</ui>
```

---

## 6. Functional Requirements

### 6.1 Code Generation (`build.rs`)

1. Trigger rebuilds automatically via `println!("cargo:rerun-if-changed=app.rui");`.
2. Resolve all `<tokens>` and merge `<styles>` classes into flat style definitions; fail the build on missing `$token` or `class` references.
3. Convert all hex colors at compile time into normalized `[f32; 4]` RGBA arrays.
4. Emit `pub const STATIC_BOXES: &[BoxInstance]` containing initial GPU-ready instance data.
5. Emit named index constants (e.g., `pub const BOX_BAR_FILL: usize = 2;`) for elements with an `id`.
6. Emit `pub struct UiState` containing:
   - Typed state fields.
   - `pub boxes: Vec<BoxInstance>` (initialized from `STATIC_BOXES`).
   - `pub boxes_dirty: bool` and `pub text_dirty: bool`.
   - Typed setter methods (e.g., `set_cpu_usage(&mut self, val: f32)`) that patch only bound array indices and set the relevant dirty flag only when the value actually changes.

### 6.2 GPU Rendering Engine (`box.wgsl` + `wgpu`)

- **Single SDF Fragment Shader:** Compute rounded corner anti-aliasing, vertical linear gradients, and soft drop shadows mathematically in one shader pass.
- **Instanced Drawing:** Render all visible boxes in a single `render_pass.draw(0..6, 0..ui.boxes.len() as u32)` call.
- **Dirty-Flag Uploads:** Call `queue.write_buffer(...)` only when `ui.boxes_dirty` is `true`, then reset the flag.
- **Alpha Blending:** Configure `BlendState::ALPHA_BLENDING` on the swapchain color target so overlapping shadows and rounded edges composite accurately.

---

## 7. Non-Functional Requirements

- **Startup Time:** Under **50 ms** from process launch to first rendered frame on modern Linux desktops (including integrated graphics).
- **Frame Rate:** Consistent **60–120 FPS** with near-zero idle CPU usage (redraw only on resize or dirty state).
- **Memory Footprint:** Zero heap allocations for static UI parsing; binary size overhead under **15 MB** (mostly `wgpu` + Vulkan driver bindings).
- **Hardware Compatibility:** Must run cleanly on Intel/AMD integrated graphics and discrete GPUs on Linux without requiring a dedicated GPU.

---

## 8. Milestones & Delivery Plan

| Phase       | Milestone           | Deliverable                                                                                            | Est. Effort |
| :---------- | :------------------ | :----------------------------------------------------------------------------------------------------- | :---------- |
| **Phase 1** | GPU Window & Shader | `winit` + `wgpu` window running `box.wgsl` with 3 hardcoded SDF boxes (gradient + shadow).             | 1–2 days    |
| **Phase 2** | AOT Schema Compiler | `build.rs` using `roxmltree` to parse `app.rui` (tokens, classes, shorthands) and emit `STATIC_BOXES`. | 2 days      |
| **Phase 3** | Box Model Layout    | Basic recursive `<row>`/`<col>` layout (`margin`, `padding`, `gap`) during codegen.                    | 2 days      |
| **Phase 4** | Colored Text        | Integrate `glyphon` to render `<text>` nodes over their parent boxes using generated text structs.     | 1–2 days    |
| **Phase 5** | In-Built State      | Generate `UiState`, `{var}` bindings, typed setters, and dirty-flag GPU buffer uploads.                | 1–2 days    |

---

## 9. Risks & Mitigations

- **Risk: Hardcoded coordinates break on window resize.**  
  _Mitigation:_ Emit a lightweight static layout tree from `build.rs` and run a numeric-only layout pass (e.g., `taffy`) only inside `WindowEvent::Resized`.
- **Risk: Slow edit-compile-preview loop.**  
  _Mitigation:_ Keep `.rui` compilation isolated in `build.rs` with strict incremental rebuild triggers so unchanged crates stay cached.
- **Risk: Missing Vulkan drivers on older Linux setups.**  
  _Mitigation:_ Enable `wgpu`'s `Backends::PRIMARY | Backends::GL` fallback during adapter initialization.

---

## 10. Success Criteria (v0.2 Done)

1. A developer edits `app.rui` (changing a `$token`, gradient, shadow, padding, or `{state}` binding), runs `cargo run`, and sees the exact updated UI on Linux.
2. Inspecting `Cargo.toml` confirms no XML/CSS parser exists in `[dependencies]`.
3. Calling a generated setter (e.g., `ui.set_cpu_usage(72.5)`) updates only the bound GPU box slot and triggers a single buffer upload with zero idle CPU usage.
4. A scene with 500+ rounded, shadowed gradient boxes renders smoothly at 60+ FPS in a single `wgpu` draw call.
