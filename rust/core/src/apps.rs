use std::path::{Path, PathBuf};

use objc2::AnyThread;
use objc2::rc::autoreleasepool;
use objc2_app_kit::{
    NSBitmapImageFileType, NSBitmapImageRep, NSCompositingOperation, NSDeviceRGBColorSpace,
    NSGraphicsContext, NSWorkspace,
};
use objc2_foundation::{NSDictionary, NSPoint, NSRect, NSSize, NSString};

/// Icons are 32 pt in both apps, so 64 px on a Retina display.
const ICON_PX: isize = 64;

#[derive(Clone, Debug)]
pub struct Entry {
    pub name: String,
    pub path: PathBuf,
    pub icon_png: Vec<u8>,
}

/// Applications with their icons, sorted by name.
pub fn installed() -> Vec<Entry> {
    let mut paths = Vec::new();
    for root in ["/Applications", "/System/Applications"] {
        collect(Path::new(root), 0, &mut paths);
    }
    if let Some(home) = std::env::var_os("HOME") {
        collect(&Path::new(&home).join("Applications"), 0, &mut paths);
    }
    let mut entries: Vec<Entry> = paths
        .into_iter()
        .filter_map(|path| {
            let name = path.file_stem()?.to_str()?.to_owned();
            let icon_png = icon(&path, ICON_PX).unwrap_or_default();
            Some(Entry { name, path, icon_png })
        })
        .collect();
    entries.sort_by_key(|e| e.name.to_lowercase());
    entries.dedup_by(|a, b| a.name == b.name);
    entries
}

fn collect(dir: &Path, depth: usize, out: &mut Vec<PathBuf>) {
    let Ok(read) = std::fs::read_dir(dir) else { return };
    for path in read.flatten().map(|e| e.path()) {
        if path.extension().is_some_and(|e| e == "app") {
            out.push(path);
        } else if depth == 0 && path.is_dir() {
            collect(&path, depth + 1, out);
        }
    }
}

pub(crate) fn icon(path: &Path, side: isize) -> Option<Vec<u8>> {
    autoreleasepool(|_| {
        let image = NSWorkspace::sharedWorkspace().iconForFile(&NSString::from_str(path.to_str()?));
        // SAFETY: null planes ask AppKit to allocate the buffer; the sizes describe 8-bit RGBA.
        let rep = unsafe {
            NSBitmapImageRep::initWithBitmapDataPlanes_pixelsWide_pixelsHigh_bitsPerSample_samplesPerPixel_hasAlpha_isPlanar_colorSpaceName_bytesPerRow_bitsPerPixel(
                NSBitmapImageRep::alloc(), std::ptr::null_mut(), side, side, 8, 4, true, false,
                NSDeviceRGBColorSpace, 0, 0,
            )
        }?;
        let context = NSGraphicsContext::graphicsContextWithBitmapImageRep(&rep)?;
        NSGraphicsContext::saveGraphicsState_class();
        NSGraphicsContext::setCurrentContext(Some(&context));
        let side = side as f64;
        let rect = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(side, side));
        image.drawInRect_fromRect_operation_fraction(rect, NSRect::ZERO, NSCompositingOperation::Copy, 1.0);
        NSGraphicsContext::restoreGraphicsState_class();
        // SAFETY: an empty property dictionary is valid for PNG.
        let png = unsafe {
            rep.representationUsingType_properties(NSBitmapImageFileType::PNG, &NSDictionary::new())
        }?;
        Some(png.to_vec())
    })
}

pub fn open(path: &Path) {
    std::process::Command::new("/usr/bin/open").arg(path).spawn().ok();
}
