# Test the real update from 2.3.14

The real 2.3.14 downloads and installs 3.0.0 from a small server on the same machine.
Nothing is published. Use a virtual machine, and take a snapshot first.

## Steps

1. Install 2.3.14 from the GitHub releases page. Open it, add your own DNS server, close it.
2. Copy this folder into the machine.
3. In a PowerShell window, from this folder, start the server and leave it open:

   ```powershell
   powershell -ExecutionPolicy Bypass -File .\serve.ps1
   ```

4. In an **administrator** PowerShell, from this folder:

   ```powershell
   powershell -ExecutionPolicy Bypass -File .\patch-old.ps1
   ```

5. Open DNS Changer from the Start menu, as a user would, and wait.

The server window should show `latest.yml` and then the installer. The app then closes,
a permission prompt may appear, and 3.0.0 opens.

## Check after the update

- [ ] Your own server and settings are there
- [ ] Connect, disconnect and flush work, without a permission prompt
- [ ] Every page looks right, in both languages and both themes
- [ ] The tray menu works, and the window can be dragged
- [ ] The desktop and Start menu shortcuts open 3.0.0
- [ ] "Installed apps" lists DNS Changer once
- [ ] After a restart, the app and DNS changes still work

## Run it again from the snapshot

| Case | What should happen |
| --- | --- |
| A standard account | Asks for an administrator password; note what is imported |
| Decline the permission prompt | 2.3.14 stays and works |
| Windows 10 without WebView2, internet on | WebView2 is installed, then 3.0.0 |
| Windows 10 without WebView2, internet off | 2.3.14 is reopened after the error |
| Your antivirus installed | Note any warning; the app must never end up missing |

## If something goes wrong

Keep these, then go back to the snapshot:

- `requests.log` in this folder
- `%APPDATA%\dnschanger\logs\main.log` (2.3.14)
- `%APPDATA%\com.dnschanger.desktop\logs\app.log` (3.0.0)
