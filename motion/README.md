# Motion for Zed (Windows x64)

This is an unofficial build. Extract the entire release zip into a writable folder and run zed.exe. The default profile is LocalAppData/ZedMotion. Avoid pointing it at an existing profile.

Use the following optional settings in settings.json. The default profile is smooth. The other presets are minimal and expressive. Speed is a multiplier from 0.25 to 4. The upstream reduce_motion setting takes priority.

```json
{
  "motion": {
    "enabled": true,
    "speed": 1.0,
    "preset": "smooth",
    "modals": true,
    "panels": true,
    "menus": true,
    "tabs": true,
    "tooltips": true,
    "notifications": true,
    "interactions": true,
    "lists": true,
    "windows": true,
    "scrolling": true
  }
}
```

| Surface | Shared component | Effect |
|---|---|---|
| Command palette, pickers, dialogs | ModalLayer | Slide and fade on entry and exit |
| Project, Git, agent, terminal | Dock | Reversible size transition |
| Triggered menus | PopoverMenu | Slide and fade both ways |
| Editor right click and submenus | Menu preset | Entry |
| Completion list and standard tooltips | Hint preset | Entry |
| Tab strip | Tab | Entry and selected color |
| Workspace notifications and toast | Notifications, ToastLayer | Entry, toast exit |
| Tree arrows | Disclosure | Rotate standard chevrons |
| Switches | Toggle | Move thumb |
| Buttons | ButtonLike | Hover color |
| Editor and UI wheel | Scroll | Ease line deltas, preserve pixel input |
| Settings, extension catalog, picker | RevealBatch | Staggered spring on initial results |
| Pane and panel contents | Content | Short spring on replacement |
| Banners | Toast | Entry |
| Project windows | MultiWorkspace | Content fade on entry |

Installed builds check [public releases](https://github.com/DrNonsense44/zed-motion/releases) on startup and hourly. No GitHub login is needed. Use Check for Updates to check now, or set `auto_update` to `false` to disable automatic checks. The editor verifies the signed manifest and archive digest before extracting anything. Restart from the update indicator or fully quit and launch the original shortcut. If a new build fails before opening its first workspace, the original launcher falls back to the last working build.

Run Rollback.ps1 in the original installation folder after exiting the app to return to the previous version and pause downloads. Remove pause-updates to resume. The original installation and one previous working version are retained.

Manual verification for a release candidate:

1. Compare a clean launch against upstream. Toggle panels rapidly while typing, verify focus, reverse halfway and check saved size.
2. Open and dismiss the palette, file finder, nested menus and an editor completion. Check Escape, outside click, keyboard navigation and fast reopen.
3. Switch, close and reorder tabs, expand a deeply nested project and scroll a large file tree. Confirm unchanged items stay still.
4. Trigger a toast, hover it, dismiss it and verify clicks reach the editor afterwards.
5. Turn on reduced motion and disable individual classes. Compare idle CPU and GPU, peak working set and frame times on the same project with motion on and off.
6. Verify a real signed manifest, a tampered zip, a failed download, upgrade and rollback before promoting a new distribution.
