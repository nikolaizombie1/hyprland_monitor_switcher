use std::process::Command;

use serde::Deserialize;

use clap::Parser;

#[derive(Debug, Deserialize, PartialEq, Eq, Clone)]
struct HyprlandWorkSpace {
    pub monitor: String,
    pub workspace_id: u64,
}

#[derive(Parser)]
struct Cli {
    /// Assign device to the newly focused workspace
    #[arg(short, long)]
    device_name: Option<String>,

    /// Cycle through all existing workspaces instead of all visible workspaces
    #[arg(short, long)]
    cycle_workspaces: bool,

    /// Focus to a given workspace
    #[arg(short, long, value_parser = clap::value_parser!(u64).range(1..))]
    focus_workspace: Option<u64>,
}

fn get_command_stdout(cmd: &mut Command) -> anyhow::Result<String> {
    Ok(String::from_utf8(cmd.output()?.stdout)?)
}
fn set_active_workspace(hyprland_workspace: u64) -> anyhow::Result<()> {
    Command::new("hyprctl")
        .args(&["dispatch", "workspace", &format!("{}", hyprland_workspace)])
        .spawn()?
        .wait()?;
    Ok(())
}

fn get_currently_active_workspace() -> anyhow::Result<HyprlandWorkSpace> {
    Ok(serde_json::from_str::<HyprlandWorkSpace>(
        &get_command_stdout(
            Command::new("bash").arg("-c").arg(
                "hyprctl -j activeworkspace | jq '. | {monitor: .monitor, workspace_id: .id}'",
            ),
        )?,
    )?)
}

fn set_hyprland_device_output(
    hyprland_workspace: &HyprlandWorkSpace,
    device: &str,
) -> anyhow::Result<()> {
    Command::new("hyprctl")
        .args(&[
            "-r",
            "--",
            "keyword",
            &format!("device[{}]:output", device),
            &hyprland_workspace.monitor,
        ])
        .spawn()?
        .wait()?;
    Ok(())
}

fn main() {
    let args = Cli::parse();

    let currently_active_workspace = match args.focus_workspace {
        Some(w) => {
            set_active_workspace(w).unwrap();
            get_currently_active_workspace().unwrap()
        }
        None => {
            let bash_command = match args.cycle_workspaces {
                false => {
                    "hyprctl -j monitors | jq '[.[] | {monitor: .name, workspace_id: .activeWorkspace.id}]'"
                }
                true => {
                    "hyprctl -j workspaces | jq '[.[] | {monitor: .monitor, workspace_id: .id}]'"
                }
            };

            let mut active_workspaces: Vec<HyprlandWorkSpace> = serde_json::from_str(
                &get_command_stdout(Command::new("bash").arg("-c").arg(bash_command)).unwrap(),
            )
            .unwrap();

            if args.cycle_workspaces {
                active_workspaces.sort_by(|x, y| x.workspace_id.cmp(&y.workspace_id));
            }

            let currently_active_workspace = get_currently_active_workspace().unwrap();
            let mut currently_active_workspace_index_index: u64 = 1;

            for (i, hyperland_workspace) in active_workspaces.iter().enumerate() {
                if *hyperland_workspace == currently_active_workspace {
                    currently_active_workspace_index_index = i as u64;
                    break;
                }
            }

            let currently_active_workspace = active_workspaces
                .get(
                    ((currently_active_workspace_index_index + 1) as usize)
                        % active_workspaces.len(),
                )
                .unwrap()
                .clone();
            set_active_workspace(currently_active_workspace.workspace_id).unwrap();
            currently_active_workspace
        }
    };

    match args.device_name {
        Some(d) => set_hyprland_device_output(&currently_active_workspace, &d).unwrap(),
        None => {}
    }
}
