use crate::{
    FixedSizeArrray,
    utils::{EnvHelper, StringRef, StringRefExt},
};
use core::ffi::CStr;

#[derive(Debug)]
pub struct Config {
    pub(crate) lock: StringRef,
    pub(crate) reboot: StringRef,
    pub(crate) shutdown: StringRef,
    pub(crate) logout: StringRef,
    pub(crate) edit_wifi: StringRef,
    pub(crate) edit_bluetooth: StringRef,
    pub(crate) open_system_monitor: StringRef,
    pub(crate) change_wallpaper: StringRef,

    pub(crate) ping: FixedSizeArrray<10, StringRef>,
    pub(crate) terminal: Terminal,
}
#[derive(Debug)]
pub struct Terminal {
    pub(crate) label: StringRef,
    pub(crate) command: FixedSizeArrray<10, StringRef>,
}

impl Config {
    pub(crate) fn read() -> Self {
        let config = Self {
            lock: string(c"LAYER_SHELL_LOCK"),
            reboot: string(c"LAYER_SHELL_REBOOT"),
            shutdown: string(c"LAYER_SHELL_SHUTDOWN"),
            logout: string(c"LAYER_SHELL_LOGOUT"),
            edit_wifi: string(c"LAYER_SHELL_EDIT_WIFI"),
            edit_bluetooth: string(c"LAYER_SHELL_EDIT_BLUETOOTH"),
            open_system_monitor: string(c"LAYER_SHELL_OPEN_SYSTEM_MONITOR"),
            change_wallpaper: string(c"LAYER_SHELL_CHANGE_WALLPAPER"),
            ping: command(c"LAYER_SHELL_PING"),
            terminal: Terminal {
                label: string(c"LAYER_SHELL_TERMINAL_LABEL"),
                command: command(c"LAYER_SHELL_TERMINAL_COMMAND"),
            },
        };

        log::info!("{config:#?}");

        config
    }
}

fn string(name: &'static CStr) -> StringRef {
    StringRef::new(EnvHelper::required(name))
}

fn command(name: &'static CStr) -> FixedSizeArrray<10, StringRef> {
    split_command(EnvHelper::required(name))
}

fn split_command(command: &str) -> FixedSizeArrray<10, StringRef> {
    let mut out = FixedSizeArrray::empty_with_default_fn(StringRef::empty);
    for part in command.split_whitespace() {
        let part = StringRef::new(part);
        out.push(part)
            .unwrap_or_else(|| panic!("command is too long: {command:?}"));
    }
    out
}
