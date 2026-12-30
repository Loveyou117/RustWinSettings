use gpui_kit::assets::{Assets as ComponentAssets, icon_assets};
use gpui_kit::{AssetSource, Result, SharedString};
use std::borrow::Cow;

pub const APP_LOGO_PATH: &str = "images/rws-app-logo.png";
const APP_LOGO_PNG: &[u8] = include_bytes!("../../../assets/icon-256.png");

icon_assets!(
    AppExtraIcons,
    [
        House,
        Laptop,
        Bluetooth,
        Wifi,
        Palette,
        Grid2x2,
        User,
        Clock,
        Gamepad2,
        Accessibility,
        Shield,
        RefreshCw,
        Blocks,
        Search,
        Sun,
        Moon,
        ExternalLink,
        Save,
        RotateCcw,
        Play,
        HardDrive,
        FolderOpen,
        Zap,
        SlidersHorizontal,
        X,
        Check,
        ChevronRight,
        ChevronLeft,
        PanelLeft,
        Sparkles,
        Mouse,
        Volume2,
        VolumeX,
        Monitor,
        Battery,
        Trash,
        Keyboard,
        Globe,
        Lock,
        Bell,
        Download,
        Cpu,
        Layers,
        ArrowRight,
        CircleCheck,
    ]
);

#[derive(Clone, Copy, Default)]
pub struct SlimAssets;

impl AssetSource for SlimAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if path == APP_LOGO_PATH {
            return Ok(Some(Cow::Borrowed(APP_LOGO_PNG)));
        }
        if let Ok(Some(bytes)) = AppExtraIcons.load(path) {
            return Ok(Some(bytes));
        }
        ComponentAssets.load(path)
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let mut list = ComponentAssets.list(path)?;
        if let Ok(extra) = AppExtraIcons.list(path) {
            list.extend(extra);
        }
        if APP_LOGO_PATH.starts_with(path) {
            list.push(APP_LOGO_PATH.into());
        }
        Ok(list)
    }
}
