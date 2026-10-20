//! Drawing on a canvas: a context told apart from the others a canvas can give.

use rydshift_browser::Error;
use rydshift_browser::sys::{
    CanvasImageSource, CanvasRenderingContext2D, CanvasRenderingContext2DDrawImageArguments,
    HtmlCanvasElement, RenderingContext, StringOrCanvasGradientOrCanvasPattern,
};

/// Fills a square, where the canvas gives a 2D context.
pub fn square(canvas: &HtmlCanvasElement, size: f64) -> Result<bool, Error> {
    let Some(RenderingContext::CanvasRenderingContext2D(context)) = canvas.get_context("2d")?
    else {
        return Ok(false);
    };
    context.set_fill_style(StringOrCanvasGradientOrCanvasPattern::String(
        "teal".to_string(),
    ));
    context.fill_rect(0.0, 0.0, size, size);
    Ok(true)
}

/// Draws a part of one canvas onto another, scaled: `drawImage`'s nine arguments, by name.
pub fn scaled(
    context: &CanvasRenderingContext2D,
    source: &HtmlCanvasElement,
    size: f64,
) -> Result<(), Error> {
    context.draw_image_with_canvas_image_source_and_unrestricted_double_and_unrestricted_double_and_unrestricted_double_and_unrestricted_double_and_unrestricted_double_and_unrestricted_double_and_unrestricted_double_and_unrestricted_double(
        CanvasRenderingContext2DDrawImageArguments {
            image: CanvasImageSource::from(source.clone()),
            sx: 0.0,
            sy: 0.0,
            sw: size,
            sh: size,
            dx: size,
            dy: size,
            dw: size * 2.0,
            dh: size * 2.0,
        },
    )?;
    Ok(())
}
