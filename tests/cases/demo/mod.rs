//! The demo window, shared: the text and SAMPLE DATA, the views and the sink, and the one wiring of the real compositor. The case runner
//! (`tests/cases/demo_window.rs`) and the example `examples/demo_window.rs` include this module by path, each with its own engine.
//!
//! Pattern: Fixture builder - one wiring, generic over the engine; the engine decides whether the window is painted offscreen or shown.

#[allow(dead_code)]
pub mod text;
#[allow(dead_code)]
pub mod views;
#[allow(dead_code)]
pub mod wiring;
