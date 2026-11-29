#[macro_use]
extern crate log;

use std::path::PathBuf;

use clap::Parser;
use emojify_tg_sticker::{EMOJI_DIMENSIONS, image::ImageReader};
use log::LevelFilter;

#[derive(Parser)]
#[command(version, about, long_about)]
/// Slice an image into 100-by-100 PNGs to use inside an emoji pack.
struct Args {
    /// Image file (preferrably PNG) to convert.
    image_path: PathBuf,
    /// Directory where to output the sliced PNGs. Defaults to input filename without the extension.
    output_dir: Option<PathBuf>,
}

fn main() -> color_eyre::eyre::Result<()> {
    let _ = color_eyre::install();
    env_logger::builder().filter_level(LevelFilter::Info).init();

    let args = Args::parse();
    let input_image = ImageReader::open(&args.image_path)?.decode()?;

    let result = emojify_tg_sticker::transform(&input_image, emojify_tg_sticker::EMOJI_DIMENSIONS)?;
    if result.cols * EMOJI_DIMENSIONS < input_image.width() {
        warn!(
            "input image width was truncated to {}px",
            result.cols * EMOJI_DIMENSIONS
        );
    }
    if result.rows() * EMOJI_DIMENSIONS < input_image.height() {
        warn!(
            "input image height was truncated to {}px",
            result.rows() * EMOJI_DIMENSIONS
        );
    }

    let outdir = args.output_dir.unwrap_or_else(|| {
        warn!("output directory was not specified; defaulting to input filename sans extension");
        args.image_path.with_extension("")
    });
    info!("outputting {} images to {:?}", result.emojis.len(), outdir);
    let _ = std::fs::create_dir_all(&outdir);

    for (idx, emoji) in result.emojis.iter().enumerate() {
        let outpath = outdir.join(format!("{:0>2}.png", idx + 1));
        emoji.save(outpath)?;
    }

    Ok(())
}
