Windows Bluetooth / Audio Switcher

What this does
- Provides a small Python Tkinter GUI to list playback audio devices and set the default device.
- Uses the PowerShell module `AudioDeviceCmdlets` (installed automatically if missing).

Limitations
- This script changes Windows' default audio endpoint; pairing/connect for Bluetooth devices should be done via Windows Settings.
- This works on Windows with PowerShell and internet access (to install the module) the first time.
- The first run may require approving a PowerShell publisher prompt for module package management.

Usage

Install Python dependencies (optional):

```bash
python -m pip install -r requirements.txt
```

Run the GUI:

```bash
python switcher.py
```

Actions in the GUI
- Click **Refresh** to reload playback devices.
- Click **Reload Theme** after editing `theme.css` to apply new styles.
- Select a device and click **Set Default** to switch Windows audio output.
- Double-click a device row to set it as default.

Theme profile
- Edit `theme.css` in the same folder to customize colors, fonts, and widget styles.
- Supported selectors: `root`, `button`, `treeview`, and `status`.
- Properties include `background`, `foreground`, `fieldbackground`, `selected-background`, `selected-foreground`, `font-family`, `font-size`, and `font-weight`.
- Adding more themes soon, but for right now, its open source and up to user and what they want



Future
- Hopefully soon I will add more of an interactive cool gui, but the base code has been completed
- To report bugs or errors email awwallace08114@gmail.com 
- Does not work well with short ranged bluetooth devices


