#![cfg_attr(windows, windows_subsystem = "windows")]

use std::env;
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::atomic::{AtomicU64, Ordering};

use mandy_areola_patcher::PatchState as MandyState;
use pester_ui_patcher::PatchState as PesterState;
use sha2::{Digest, Sha256};

const MANDY_RELATIVE: &str = "g/data/ttdb/peds/ttdb_peds_1_3.ttpf";
const PESTER_RELATIVE: &str = "g/data/ttdb/ui/ttdb_ui.ttpf";
static STAGING_ID: AtomicU64 = AtomicU64::new(0);

struct StagingDir(PathBuf);

impl Drop for StagingDir {
    fn drop(&mut self) {
        if let Err(error) = fs::remove_dir_all(&self.0) {
            if error.kind() != std::io::ErrorKind::NotFound {
                eprintln!("Cannot remove temporary directory {}: {error}", self.0.display());
            }
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<_> = env::args_os().skip(1).collect();
    #[cfg(windows)]
    if args.is_empty() {
        return gui();
    }
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("ERROR: {error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(windows)]
fn gui() -> ExitCode {
    use rfd::{FileDialog, MessageButtons, MessageDialog, MessageDialogResult, MessageLevel};

    let answer = MessageDialog::new()
        .set_title("VISF Texture Generator / VISF 纹理生成器")
        .set_description(
            "Close the game and runner. Select the original game folder, then the extracted VISF \
             package folder. A new mods folder will be generated there; existing files are not replaced.\n\n\
             请先关闭游戏和运行器。选择原版游戏目录，再选择解压后的 VISF 安装包目录。\
             程序将在其中生成新的 mods 文件夹，不会覆盖现有文件。",
        )
        .set_buttons(MessageButtons::OkCancel)
        .show();
    if answer != MessageDialogResult::Ok {
        return ExitCode::SUCCESS;
    }
    let Some(game) = FileDialog::new()
        .set_title("Select game folder / 选择游戏目录")
        .pick_folder()
    else {
        return ExitCode::SUCCESS;
    };
    let mut dialog = FileDialog::new()
        .set_title("Select extracted VISF package folder / 选择解压后的 VISF 安装包目录");
    if let Ok(exe) = env::current_exe() {
        if let Some(parent) = exe.parent() {
            dialog = dialog.set_directory(parent);
        }
    }
    let Some(output) = dialog.pick_folder() else {
        return ExitCode::SUCCESS;
    };
    MessageDialog::new()
        .set_title("VISF Texture Generator / VISF 纹理生成器")
        .set_description("Generating and verifying files may take several minutes.\n\n生成和校验文件可能需要几分钟，请耐心等待。")
        .set_buttons(MessageButtons::Ok)
        .show();
    let (level, message, code) = match generate(&game, &output) {
        Ok(()) => (
            MessageLevel::Info,
            format!(
                "Generated {}. Copy mods and plugins to your VISE directory; see README.\n\n\
                 已生成 {}。请将 mods 和 plugins 复制到 VISE 目录，详见 README。",
                output.join("mods").display(), output.join("mods").display()
            ),
            ExitCode::SUCCESS,
        ),
        Err(error) => (
            MessageLevel::Error,
            format!("Generation failed / 生成失败:\n\n{error}"),
            ExitCode::FAILURE,
        ),
    };
    MessageDialog::new()
        .set_title("VISF Texture Generator / VISF 纹理生成器")
        .set_level(level)
        .set_description(&message)
        .set_buttons(MessageButtons::Ok)
        .show();
    code
}

fn run(args: &[std::ffi::OsString]) -> Result<(), String> {
    match args {
        [command] if command == "--help" || command == "-h" || command == "help" => {
            eprintln!("Usage: Generate-VISF-Textures.exe generate <game-directory> <output-directory>\nCreates a new mods directory in the output directory; never modifies game files.");
            Ok(())
        }
        [command, game, output] if command == "generate" => generate(Path::new(game), Path::new(output)),
        _ => Err("Usage: Generate-VISF-Textures.exe generate <game-directory> <output-directory>".into()),
    }
}

fn canonical_directory(path: &Path) -> Result<PathBuf, String> {
    let canonical = fs::canonicalize(path)
        .map_err(|error| format!("Cannot resolve directory / 无法解析目录 {}: {error}", path.display()))?;
    if !canonical.is_dir() {
        return Err(format!("Not a directory / 不是目录: {}", path.display()));
    }
    Ok(canonical)
}

fn create_staging_dir(root: &Path) -> Result<StagingDir, String> {
    for _ in 0..32 {
        let id = STAGING_ID.fetch_add(1, Ordering::Relaxed);
        let candidate = root.join(format!(".visf-textures-{}-{id}", std::process::id()));
        match fs::create_dir(&candidate) {
            Ok(()) => return Ok(StagingDir(candidate)),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(format!("Cannot create temporary directory / 无法创建临时目录 {}: {error}", candidate.display())),
        }
    }
    Err("Cannot allocate a temporary directory / 无法分配临时目录".into())
}

fn sha256_file(path: &Path) -> Result<Vec<u8>, String> {
    let mut file = File::open(path)
        .map_err(|error| format!("Cannot open / 无法打开 {}: {error}", path.display()))?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0u8; 8 * 1024 * 1024];
    loop {
        let count = file.read(&mut buffer)
            .map_err(|error| format!("Cannot hash / 无法计算哈希 {}: {error}", path.display()))?;
        if count == 0 {
            return Ok(hasher.finalize().to_vec());
        }
        hasher.update(&buffer[..count]);
    }
}

fn generate(game_dir: &Path, output_dir: &Path) -> Result<(), String> {
    let game_dir = canonical_directory(game_dir)?;
    let output_dir = canonical_directory(output_dir)?;
    if !game_dir.join("game_scarlett_master.exe").is_file() {
        return Err("The game directory must contain game_scarlett_master.exe / 游戏目录必须包含 game_scarlett_master.exe".into());
    }
    let mods = output_dir.join("mods");
    if mods.starts_with(&game_dir) || game_dir.starts_with(&mods) {
        return Err("Output mods must not be inside or contain the game directory / 输出 mods 不能位于游戏目录内或包含游戏目录".into());
    }
    if output_dir.join("vise_core.dll").exists() {
        return Err("Choose the extracted VISF package folder, not the VISE runner directory / 请选择解压后的 VISF 安装包目录，而不是 VISE 运行器目录".into());
    }
    match fs::symlink_metadata(&mods) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Ok(_) => return Err(format!("Output already exists; nothing overwritten / 输出已存在，未覆盖任何文件: {}", mods.display())),
        Err(error) => return Err(format!("Cannot inspect / 无法检查 {}: {error}", mods.display())),
    }

    let source_mandy = game_dir.join("data/ttdb/peds/ttdb_peds_1_3.ttpf");
    let source_pester = game_dir.join("data/ttdb/ui/ttdb_ui.ttpf");
    let mandy_info = mandy_areola_patcher::inspect(&source_mandy);
    if mandy_info.state != MandyState::Stock {
        return Err(format!("Mandy source must be recognized stock / Mandy 源文件必须为可识别的原版: {}", mandy_info.detail));
    }
    let pester_info = pester_ui_patcher::inspect(&source_pester);
    if pester_info.state != PesterState::Stock
        || pester_info.chunks_sha256.as_deref() != Some(pester_ui_patcher::STOCK_52_SHA256)
    {
        return Err(format!("Pester source must be recognized stock / Pester 源文件必须为可识别的原版: {}", pester_info.detail));
    }
    let source_mandy_hash = sha256_file(&source_mandy)?;
    let source_pester_hash = sha256_file(&source_pester)?;
    let staging = create_staging_dir(&output_dir)?;
    let staged_mandy = staging.0.join("mandy.ttpf");
    let staged_pester = staging.0.join("pester.ttpf");
    mandy_areola_patcher::write_patched_copy(&source_mandy, &staged_mandy, |message| println!("{message}"))
        .map_err(|error| format!("Mandy generation failed / Mandy 生成失败: {error}"))?;
    pester_ui_patcher::write_patched_copy(&source_pester, &staged_pester, |message| println!("{message}"))
        .map_err(|error| format!("Pester generation failed / Pester 生成失败: {error}"))?;
    if mandy_areola_patcher::inspect(&staged_mandy).state != MandyState::Patched
        || pester_ui_patcher::inspect(&staged_pester).state != PesterState::Patched
    {
        return Err("Generated texture validation failed / 生成的纹理校验失败".into());
    }
    if sha256_file(&source_mandy)? != source_mandy_hash || sha256_file(&source_pester)? != source_pester_hash {
        return Err("A game source file changed during generation; no output published / 游戏源文件在生成期间发生变化，未发布输出".into());
    }
    publish(&mods, &staged_mandy, &staged_pester)?;
    println!("Generated {}. Copy mods and plugins to VISE.", mods.display());
    Ok(())
}

fn publish(mods: &Path, mandy: &Path, pester: &Path) -> Result<(), String> {
    fs::create_dir(mods)
        .map_err(|error| format!("Cannot create new output / 无法创建新输出 {}: {error}", mods.display()))?;
    let mut created_files: Vec<PathBuf> = Vec::new();
    let mut created_dirs: Vec<PathBuf> = Vec::new();
    let result = (|| {
        for component in ["g", "g/data", "g/data/ttdb", "g/data/ttdb/peds", "g/data/ttdb/ui"] {
            let dir = mods.join(component);
            fs::create_dir(&dir).map_err(|error| format!("Cannot create / 无法创建 {}: {error}", dir.display()))?;
            created_dirs.push(dir);
        }
        for (source, relative) in [(mandy, MANDY_RELATIVE), (pester, PESTER_RELATIVE)] {
            let destination = mods.join(relative);
            fs::hard_link(source, &destination).map_err(|error| format!("Cannot publish / 无法生成 {}: {error}", destination.display()))?;
            created_files.push(destination);
        }
        Ok(())
    })();
    if let Err(error) = result {
        let mut errors = Vec::new();
        for file in created_files.iter().rev() {
            if let Err(e) = fs::remove_file(file) {
                errors.push(format!("{}: {e}", file.display()));
            }
        }
        for dir in created_dirs.iter().rev().chain(std::iter::once(&mods.to_path_buf())) {
            if let Err(e) = fs::remove_dir(dir) {
                errors.push(format!("{}: {e}", dir.display()));
            }
        }
        if !errors.is_empty() {
            return Err(format!("{error}; cleanup failed / 清理失败: {}", errors.join("; ")));
        }
        return Err(error);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn publish_creates_expected_files_and_rejects_existing_output() {
        let root = create_staging_dir(&env::temp_dir()).unwrap();
        let mandy = root.0.join("mandy");
        let pester = root.0.join("pester");
        fs::write(&mandy, b"mandy").unwrap();
        fs::write(&pester, b"pester").unwrap();
        let mods = root.0.join("mods");
        publish(&mods, &mandy, &pester).unwrap();
        assert_eq!(fs::read(mods.join(MANDY_RELATIVE)).unwrap(), b"mandy");
        assert_eq!(fs::read(mods.join(PESTER_RELATIVE)).unwrap(), b"pester");
        assert!(publish(&mods, &mandy, &pester).is_err());
        assert_eq!(fs::read(mods.join(MANDY_RELATIVE)).unwrap(), b"mandy");
    }

    #[test]
    fn publish_removes_partial_output_on_failure() {
        let root = create_staging_dir(&env::temp_dir()).unwrap();
        let mandy = root.0.join("mandy");
        fs::write(&mandy, b"mandy").unwrap();
        let mods = root.0.join("mods");
        assert!(publish(&mods, &mandy, &root.0.join("missing")).is_err());
        assert!(!mods.exists());
    }

    #[test]
    fn rejects_game_directory_as_output_and_legacy_commands() {
        let root = create_staging_dir(&env::temp_dir()).unwrap();
        fs::write(root.0.join("game_scarlett_master.exe"), b"fixture").unwrap();
        assert!(generate(&root.0, &root.0).unwrap_err().contains("game directory"));
        assert!(run(&["uninstall".into(), root.0.as_os_str().into()]).is_err());
    }
}
