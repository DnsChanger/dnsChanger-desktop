# Changelog

# 3.0.0 (pre-release, Windows)
- rewritten in Rust with Tauri; the installer went from 117 MB to 6 MB
- replaces 2.3.x and keeps your servers and settings
- new Explore list with filters and a details panel
- Tools in a side list; the shutdown timer shows a countdown
- Settings in categories, with a language picker
- fix: a shutdown preset after midnight could pick yesterday

# 2.3.9
- improve UI
- add tools page with IP info and shutdown utilities
- fix some bugs


# 2.3.8
- Fix/tsconfig
- improve UI

# v2.3.7
- Refactor/UI and codebase overhaul by @sajjadmrx in https://github.com/DnsChanger/dnsChanger-desktop/pull/211
-  feat: add target benchmark and ping testing for DNS servers by @sajjadmrx [#198](https://github.com/DnsChanger/dnsChanger-desktop/issues/198)


# v2.3.6
- removed wmic - fixed [#123](https://github.com/DnsChanger/dnsChanger-desktop/issues/123)

# v2.3.5
- feat: add shutdown scheduling functionality with IPC integration
- refactor: use sass instead of node-sass by @brutalchrist in https://github.com/DnsChanger/dnsChanger-desktop/pull/129

# v2.3.4
- improved: improve UI

# v2.3.3
- feat: added WMIC availability check and helper modal for Windows users [#74](https://github.com/DnsChanger/dnsChanger-desktop/issues/74)
- improved: removed close button from alert notification

# v2.3.2
- chore: update dependencies
- fix: integration with google analytics (serve static files)

# v2.3.1
- feat: integrate with the google analytics for future improvements

# v2.3.0

- feat: Flush DNS cache [#58](https://github.com/DnsChanger/dnsChanger-desktop/issues/58)
- feat: Enable changing installation directory for NSIS installer [#69](https://github.com/DnsChanger/dnsChanger-desktop/issues/69)
- improved: Add custom server dialog
- layout(home): Reposition and align homepage action buttons


# v2.2.0
- feat: Default Server, set the default DNS server for your system. This will be used when no custom server is set.
  (Optional)
- feat(explore): implement search for servers
- feat(explore): implement refresh for servers
- feat(explore): improve fetching servers
- feat(settings): added open log file
- feat(settings): added open dev tools


# v2.1.12

- feat: Default Server, set the default DNS server for your system. This will be used when no custom server is set.
  (Optional)
- feat: added open log file
- Refactor setting page layout

# v2.1.12

- feat(explore): implement dynamic ping for servers
- Fix UI layout and update loading message
- fixed: Startup #66
- improved(settings): improve UI

# v2.1.11

- feat: pin favorite server
- ui: dialogs improvement [issues #57](https://github.com/DnsChanger/dnsChanger-desktop/issues/57)

## v2.1.10

- ui: setting page improvement
- ui: main page improvement
- feat: enable/disable analytic
- feat: change & switch Network Interface [ Windows ]
- fixed: error when macOS not support Ethernet [PR #51](https://github.com/DnsChanger/dnsChanger-desktop/pull/51)

## v2.1.9

- feat: Ethernet for mac mini and mac studio [PR #49](https://github.com/DnsChanger/dnsChanger-desktop/pull/49)
- feat: Change Network Interface [windows]

## v2.1.8

- feat: delete favorite server
- added zip target #43
- fixed: custom server modal styles & add close button
- fixed: #44

## v2.1.7

- Fixing the issue of a white screen on Windows

## v2.1.6

- Fixing the display of default Mac buttons

## v2.1.5

- Visual improvements

## v2.1.4

- Visual improvements on the main page and explorer

## v2.1.3

- Adding ping refresh
- Changing the appearance of server address copy
- Improvements in theme selection appearance

## v2.1.2

- Visual changes on the main page
- Visual changes in the environment for adding custom servers

## v2.1.1

- Adding connection status to the taskbar
- Adding an icon to the tray menu
- Fixing the automatic update issue

## v2.1.0

- Disabling text selection
- Detecting the operating system theme
- Adding "Minimize to tray"
- Making server changes easier
- Changing the program name
- Visual improvements

## v2.0.0

- Adding support for macOS operating systems
- Adding server score display
- Improving the explorer page

## v1.9.0

- Visual changes
- Optimization
- Adding the explorer section
- Quick launch/run
- Automatic updates

## v1.7.0

- ⏲️ Adding a ping test
- 🎨 Visual changes on the main page
- 🎨 ⚙️ Visual changes in the settings page
- 🖼️ Changing the logo

## v1.6.0

- 🎨 Visual changes in the servers section
- 🌍 Full multilingual support

## v1.5.0

- 🧹 Improving program performance
- 🎨 Visual changes
- ⏳ Adding a loading page

## v1.4.0

- Adding multiple languages (Farsi, English)
- Fixing several minor issues

## v1.3.0

- Fixing the issue of icon display in all modes
- Fixing the automatic update issue
- Adding a settings section and automatic program execution settings
- Visual changes

## v1.2.0

- Adding a repository to get the latest DNS information
- Removing a server from the list
- Visual changes

## v1.1.0

- Adding the ability to add custom DNS servers
- Detecting the current DNS during program execution
- Adding theme changes
- Adding Linux support

## v1.0.0

- Initial release
