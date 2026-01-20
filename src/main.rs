use anyhow::{Context, Result};
use clap::Parser;
use std::fs;
use std::path::{Path, PathBuf};

/// 当前支持的宿主平台
#[derive(Debug, Clone, Copy)]
enum Host {
    Cursor,
    Codex,
    Claude,
    Gemini,
    Windsurf,
    Antigravity,
    Copilot,
    Kiro,
    Qoder,
    Rocode,
    Trae,
    Opencode,
    Continue,
}

impl Host {
    /// 所有支持的宿主列表
    fn all() -> &'static [Host] {
        &[
            Host::Cursor,
            Host::Codex,
            Host::Claude,
            Host::Gemini,
            Host::Windsurf,
            Host::Antigravity,
            Host::Copilot,
            Host::Kiro,
            Host::Qoder,
            Host::Rocode,
            Host::Trae,
            Host::Opencode,
            Host::Continue,
        ]
    }

    /// 返回宿主对应的技能目录
    fn skill_dir(&self) -> &'static str {
        match self {
            Host::Cursor => ".cursor/skills",
            Host::Codex => ".codex/skills",
            Host::Claude => ".claude/skills",
            Host::Gemini => ".gemini/skills",
            Host::Windsurf => ".windsurf/skills",
            Host::Antigravity => ".antigravity/skills",
            Host::Copilot => ".copilot/skills",
            Host::Kiro => ".kiro/skills",
            Host::Qoder => ".qoder/skills",
            Host::Rocode => ".roocode/skills",
            Host::Trae => ".trae/skills",
            Host::Opencode => ".opencode/skills",
            Host::Continue => ".continue/skills",
        }
    }

    fn name(&self) -> &'static str {
        match self {
            Host::Cursor => "cursor",
            Host::Codex => "codex",
            Host::Claude => "claude",
            Host::Gemini => "gemini",
            Host::Windsurf => "windsurf",
            Host::Antigravity => "antigravity",
            Host::Copilot => "copilot",
            Host::Kiro => "kiro",
            Host::Qoder => "qoder",
            Host::Rocode => "roocode",
            Host::Trae => "trae",
            Host::Opencode => "opencode",
            Host::Continue => "continue",
        }
    }
}

/// CLI 参数
#[derive(Parser, Debug)]
#[clap(version, about = "安装技能目录到多个宿主工具")]
struct Args {
    /// 待安装的技能目录
    source: PathBuf,

    /// 仅安装到特定宿主，多个可以重复指定
    #[clap(long, value_parser = parse_host, value_name = "HOST")]
    host: Vec<Host>,
}

fn parse_host(input: &str) -> Result<Host, String> {
    let lower = input.to_ascii_lowercase();
    for host in Host::all() {
        if host.name() == lower {
            return Ok(*host);
        }
    }
    Err(format!("未知宿主: {}", input))
}

fn main() -> Result<()> {
    let args = Args::parse();
    let source = args
        .source
        .canonicalize()
        .with_context(|| format!("无法定位源目录 {}", args.source.display()))?;
    if !source.is_dir() {
        anyhow::bail!("源路径不是目录: {}", source.display());
    }

    let hosts = if args.host.is_empty() {
        Host::all().to_vec()
    } else {
        args.host.clone()
    };

    for host in hosts {
        install_to_host(&source, host)?;
    }

    Ok(())
}

/// 确保宿主技能目录存在并返回其路径
fn ensure_host_skill_dir(host: Host) -> Result<PathBuf> {
    let home_dir = home::home_dir().context("无法获取家目录")?;
    let target_dir = home_dir.join(host.skill_dir());

    if target_dir.exists() && !target_dir.is_dir() {
        anyhow::bail!("目标路径存在但不是目录: {}", target_dir.display());
    }

    fs::create_dir_all(&target_dir)
        .with_context(|| format!("创建技能目录失败: {}", target_dir.display()))?;

    Ok(target_dir)
}

fn install_to_host(source: &Path, host: Host) -> Result<()> {
    let target_dir = ensure_host_skill_dir(host)?;

    let skill_name = source
        .file_name()
        .ok_or_else(|| anyhow::anyhow!("源目录缺少名称: {}", source.display()))?;
    let destination = target_dir.join(skill_name);

    if destination.exists() {
        fs::remove_dir_all(&destination)
            .with_context(|| format!("清理已存在的目标 {} 失败", destination.display()))?;
    }

    copy_dir_recursive(source, &destination).with_context(|| {
        format!(
            "复制 {} 到 {} 时失败",
            source.display(),
            destination.display()
        )
    })?;

    println!(
        "已安装 {} 到 {}",
        skill_name.to_string_lossy(),
        destination.display()
    );

    Ok(())
}

/// 简单递归复制
fn copy_dir_recursive(from: &Path, to: &Path) -> Result<()> {
    fs::create_dir_all(to)?;
    for entry in walkdir::WalkDir::new(from) {
        let entry = entry?;
        let relative = entry.path().strip_prefix(from).unwrap();
        let target_path = to.join(relative);
        if entry.file_type().is_dir() {
            fs::create_dir_all(&target_path)?;
        } else if entry.file_type().is_file() {
            if let Some(parent) = target_path.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::copy(entry.path(), &target_path)?;
        } else if entry.file_type().is_symlink() {
            fs::copy(entry.path(), &target_path)?;
        }
    }
    Ok(())
}
