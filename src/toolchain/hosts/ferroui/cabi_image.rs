//! Pictures FerroUI decodes once and draws again ([FERROUI-CAPI-HOST], `ferroui.h`).

use super::{last_error, FerroHandle, FerroStatus};

extern "C" {
    fn ferro_bitmap_decode(data: *const u8, length: i64, flags: i32) -> FerroHandle;
    fn ferro_draw_push_opacity(context: i64, opacity: f64) -> FerroStatus;
    fn ferro_draw_image(
        context: i64,
        image: FerroHandle,
        source_x: f64,
        source_y: f64,
        source_width: f64,
        source_height: f64,
        x: f64,
        y: f64,
        width: f64,
        height: f64,
        interpolation: i32,
    ) -> FerroStatus;
}

/// `FERRO_INTERPOLATION_MEDIUM` of `ferroui.h`: smooth where a picture is drawn smaller than it is.
const INTERPOLATION_MEDIUM: i32 = 3;

/// Decodes the bytes of a PNG, JPEG or WebP file into a bitmap the caller releases.
pub fn decode(bytes: &[u8]) -> Result<FerroHandle, String> {
    let length = i64::try_from(bytes.len()).map_err(|problem| problem.to_string())?;
    // SAFETY: `bytes` holds `length` readable bytes for the whole call, on the UI thread; FerroUI keeps its own copy.
    match unsafe { ferro_bitmap_decode(bytes.as_ptr(), length, 0) } {
        0 => Err(last_error()),
        bitmap => Ok(bitmap),
    }
}

/// Draws the whole of `image` into `(x, y, width, height)`.
pub fn draw(ctx: i64, image: FerroHandle, (x, y, width, height): (f64, f64, f64, f64)) {
    // SAFETY: draws a live bitmap inside `on_render`; a source without a size means all of it.
    let _ = unsafe { ferro_draw_image(ctx, image, 0.0, 0.0, 0.0, 0.0, x, y, width, height, INTERPOLATION_MEDIUM) };
}

/// Draws what follows at `opacity`, until `draw_pop`.
pub fn push_opacity(ctx: i64, opacity: f64) {
    // SAFETY: called inside `on_render`; its caller pops it.
    let _ = unsafe { ferro_draw_push_opacity(ctx, opacity) };
}
