use super::Platform;
use crate::{context::Context, resize::Resize};
use std::{fs, io::ErrorKind};

pub struct FlutterPlatform {
    resize: Resize,
}

impl FlutterPlatform {
    pub fn create(resize: Resize) -> Box<dyn Platform> {
        Box::new(FlutterPlatform { resize })
    }
}

impl Platform for FlutterPlatform {
    fn create_images(&self, ctx: &Context) -> Result<(), String> {
        let out_dir = ctx.get_arg_out_dir();

        match fs::create_dir_all(out_dir) {
            Ok(_) => {
                self.resize.create_mdpi(&format!("{}/1.5x", out_dir));
                self.resize.create_hdpi(&format!("{}/2.0x", out_dir));
                self.resize.create_xhdpi(&format!("{}/3.0x", out_dir));
                self.resize.create_xxhdpi(&format!("{}/4.0x", out_dir));
                self.resize.create_xxxhdpi(out_dir);

                Ok(())
            }
            Err(err) => match err.kind() {
                ErrorKind::AlreadyExists => {
                    eprintln!("Directory already exists: {}", out_dir);
                    Err(format!("Directory already exists: {}", out_dir))
                }
                _ => Err(format!("Error creating directory: {}", err)),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::DynamicImage;
    use std::collections::HashMap;

    #[test]
    fn returns_an_error_if_output_parent_is_a_file() {
        let out = std::env::current_exe().unwrap().join("images");
        let ctx = Context::new(HashMap::from([(
            "--outdir".into(),
            Some(out.to_string_lossy().into_owned()),
        )]));
        let resize = Resize::new(DynamicImage::new_rgba8(4, 4), "test".into(), false);
        let result = FlutterPlatform::create(resize).create_images(&ctx);
        assert!(result.is_err());
    }
}
