import os
import subprocess
import json
import sys
import threading
import tkinter as tk
import tkinter.font as tkfont
from tkinter import ttk, messagebox

POWERSHELL = "powershell"

PS_CHECK_MODULE = "Get-Module -ListAvailable -Name AudioDeviceCmdlets | ConvertTo-Json -Depth 3"
PS_INSTALL_MODULE = "Install-Module -Name AudioDeviceCmdlets -Scope CurrentUser -Force -SkipPublisherCheck -Confirm:$false"

PS_LIST_DEVICES = "Import-Module AudioDeviceCmdlets; Get-AudioDevice -List | ConvertTo-Json -Depth 4"
PS_LIST_PLAYBACK = "Import-Module AudioDeviceCmdlets; Get-AudioDevice -Playback | ConvertTo-Json -Depth 4"
PS_SET_DEFAULT_BY_INDEX = "Import-Module AudioDeviceCmdlets; Set-AudioDevice -Index {index}"

HERE = os.path.dirname(os.path.abspath(__file__))
CSS_FILE = os.path.join(HERE, 'theme.css')
DEFAULT_THEME_CSS = '''/* Theme profile for TwoBlueTooh switcher */
root {
    background: #111827;
    foreground: #e5e7eb;
    font-family: Segoe UI;
    font-size: 10;
}

frame {
    background: #111827;
    bordercolor: #334155;
}

button {
    background: #1f2937;
    foreground: #e5e7eb;
    borderwidth: 1;
    relief: flat;
    padding: 7 16;
}

treeview {
    background: #0f172a;
    foreground: #e2e8f0;
    fieldbackground: #0f172a;
    bordercolor: #334155;
    rowheight: 26;
    selected-background: #2563eb;
    selected-foreground: #ffffff;
}

status {
    foreground: #94a3b8;
}
'''


def run_ps(cmd):
    full = [POWERSHELL, "-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", cmd]
    try:
        p = subprocess.run(full, capture_output=True, text=True, check=False)
    except FileNotFoundError:
        return None, "PowerShell not found on PATH. This script requires PowerShell."
    return p, None


def ensure_module():
    p, err = run_ps(PS_CHECK_MODULE)
    if err:
        return False, err
    if p.returncode != 0 or not p.stdout.strip():
        p2, err2 = run_ps(PS_INSTALL_MODULE)
        if err2:
            return False, err2
        if p2.returncode != 0:
            return False, p2.stderr
    return True, None


def parse_css_profile(css_text):
    profile = {}
    current = None
    for raw_line in css_text.splitlines():
        line = raw_line.strip()
        if not line or line.startswith('/*') or line.startswith('//'):
            continue
        if line.endswith('{'):
            current = line[:-1].strip()
            profile[current] = {}
            continue
        if line == '}':
            current = None
            continue
        if current and ':' in line:
            key, value = line.split(':', 1)
            key = key.strip()
            value = value.strip().rstrip(';')
            profile[current][key] = value
    return profile


def load_theme_profile():
    if not os.path.exists(CSS_FILE):
        try:
            with open(CSS_FILE, 'w', encoding='utf-8') as f:
                f.write(DEFAULT_THEME_CSS)
        except OSError:
            pass
    try:
        with open(CSS_FILE, 'r', encoding='utf-8') as f:
            return parse_css_profile(f.read())
    except OSError:
        return parse_css_profile(DEFAULT_THEME_CSS)


def apply_theme(profile, style, root):
    if 'root' in profile:
        root_style = profile['root']
        if 'background' in root_style:
            root.configure(bg=root_style['background'])
        if 'font-family' in root_style or 'font-size' in root_style or 'font-weight' in root_style:
            family = root_style.get('font-family', 'Segoe UI')
            size = int(root_style.get('font-size', '10'))
            weight = root_style.get('font-weight', 'normal')
            font_obj = tkfont.Font(root=root, family=family, size=size, weight=weight)
            root.option_add('*Font', font_obj)
    if 'clam' in style.theme_names():
        style.theme_use('clam')
    if 'frame' in profile:
        frame_style = profile['frame']
        style.configure('TFrame', background=frame_style.get('background'))
        if 'bordercolor' in frame_style:
            style.configure('TFrame', bordercolor=frame_style.get('bordercolor'))
    if 'button' in profile:
        button_style = profile['button']
        kwargs = {
            'background': button_style.get('background'),
            'foreground': button_style.get('foreground')
        }
        if 'borderwidth' in button_style:
            kwargs['borderwidth'] = int(button_style['borderwidth'])
        if 'relief' in button_style:
            kwargs['relief'] = button_style['relief']
        if 'padding' in button_style:
            kwargs['padding'] = tuple(int(x) for x in button_style['padding'].split())
        style.configure('TButton', **kwargs)
    if 'treeview' in profile:
        tree_style = profile['treeview']
        kwargs = {
            'background': tree_style.get('background'),
            'fieldbackground': tree_style.get('fieldbackground'),
            'foreground': tree_style.get('foreground')
        }
        if 'bordercolor' in tree_style:
            kwargs['bordercolor'] = tree_style.get('bordercolor')
        if 'rowheight' in tree_style:
            kwargs['rowheight'] = int(tree_style['rowheight'])
        style.configure('Treeview', **kwargs)
        style.map('Treeview',
                  background=[('selected', tree_style.get('selected-background', tree_style.get('background')))],
                  foreground=[('selected', tree_style.get('selected-foreground', tree_style.get('foreground')))])
    if 'status' in profile:
        status_style = profile['status']
        style.configure('TLabel', foreground=status_style.get('foreground'))


def list_devices(playback_only=True):
    ok, err = ensure_module()
    if not ok:
        return None, err
    cmd = PS_LIST_PLAYBACK if playback_only else PS_LIST_DEVICES
    p, _ = run_ps(cmd)
    if p is None:
        return None, "PowerShell not found."
    if p.returncode != 0:
        return None, p.stderr
    out = p.stdout.strip()
    if not out:
        return [], None
    try:
        data = json.loads(out)
    except json.JSONDecodeError:
        try:
            data = json.loads(out + "\n")
        except Exception:
            return None, f"Could not parse PowerShell output:\n{out}"
    if isinstance(data, dict):
        data = [data]
    devices = []
    for i, d in enumerate(data):
        name = d.get('Name') or d.get('DeviceName') or d.get('FriendlyName') or d.get('InterfaceFriendlyName') or d.get('DeviceID')
        idx = d.get('Index') if 'Index' in d else i
        default = d.get('Default') if 'Default' in d else False
        devices.append({'index': idx, 'name': name, 'default': default, 'raw': d})
    return devices, None


def set_default(index):
    ok, err = ensure_module()
    if not ok:
        return False, err
    cmd = PS_SET_DEFAULT_BY_INDEX.format(index=index)
    p, _ = run_ps(cmd)
    if p is None:
        return False, "PowerShell not found."
    if p.returncode != 0:
        return False, p.stderr
    return True, None


class SwitcherGUI(tk.Tk):
    def __init__(self):
        super().__init__()
        self.title("Audio Device Switcher")
        self.geometry("700x400")
        self.style = ttk.Style(self)
        self.theme_profile = load_theme_profile()
        apply_theme(self.theme_profile, self.style, self)
        self.create_widgets()
        self.refresh_devices()

    def create_widgets(self):
        frm = ttk.Frame(self)
        frm.pack(fill=tk.BOTH, expand=True, padx=8, pady=8)

        # View of devices
        cols = ("index", "default", "name")
        self.tree = ttk.Treeview(frm, columns=cols, show='headings')
        self.tree.heading('index', text='Index')
        self.tree.heading('default', text='Default')
        self.tree.heading('name', text='Name')
        self.tree.column('index', width=60, anchor='center')
        self.tree.column('default', width=60, anchor='center')
        self.tree.column('name', width=520, anchor='w')
        self.tree.bind('<Double-1>', self.on_double_click)
        self.tree.pack(fill=tk.BOTH, expand=True, side=tk.TOP)

        # Buttons
        btns = ttk.Frame(frm)
        btns.pack(fill=tk.X, pady=(8,0))
        self.refresh_btn = ttk.Button(btns, text='Refresh', command=self.refresh_devices)
        self.refresh_btn.pack(side=tk.LEFT)
        self.reload_btn = ttk.Button(btns, text='Reload Theme', command=self.reload_theme)
        self.reload_btn.pack(side=tk.LEFT, padx=(8,0))
        self.set_btn = ttk.Button(btns, text='Set Default', command=self.on_set_default)
        self.set_btn.pack(side=tk.LEFT, padx=(8,0))
        self.exit_btn = ttk.Button(btns, text='Exit', command=self.destroy)
        self.exit_btn.pack(side=tk.RIGHT)

        # Status
        self.status = tk.StringVar(value='Ready')
        status_lbl = ttk.Label(self, textvariable=self.status)
        status_lbl.pack(fill=tk.X, padx=8, pady=(4,8))

    def set_status(self, text):
        self.status.set(text)

    def refresh_devices(self):
        self.set_ui_enabled(False)
        self.set_status('Refreshing...')
        thread = threading.Thread(target=self._refresh_thread, daemon=True)
        thread.start()

    def _refresh_thread(self):
        devices, err = list_devices(playback_only=True)
        def update_ui():
            self.tree.delete(*self.tree.get_children())
            if err:
                messagebox.showerror('Error', err)
                self.set_status('Error')
            else:
                for d in devices:
                    mark = '*' if d.get('default') else ''
                    self.tree.insert('', 'end', values=(d['index'], mark, d['name']))
                self.set_status(f'Found {len(devices)} devices')
            self.set_ui_enabled(True)
        self.after(0, update_ui)

    def set_ui_enabled(self, enabled=True):
        state = 'normal' if enabled else 'disabled'
        self.refresh_btn.config(state=state)
        self.reload_btn.config(state=state)
        self.set_btn.config(state=state)

    def reload_theme(self):
        self.theme_profile = load_theme_profile()
        apply_theme(self.theme_profile, self.style, self)
        self.set_status('Theme reloaded')

    def get_selected_index(self):
        sel = self.tree.selection()
        if not sel:
            return None
        vals = self.tree.item(sel[0], 'values')
        try:
            return int(vals[0])
        except Exception:
            return None

    def on_set_default(self):
        idx = self.get_selected_index()
        if idx is None:
            messagebox.showinfo('Select device', 'Please select a device first')
            return
        self.set_ui_enabled(False)
        self.set_status(f'Setting default to {idx}...')
        thread = threading.Thread(target=self._set_thread, args=(idx,), daemon=True)
        thread.start()

    def _set_thread(self, idx):
        ok, err = set_default(idx)
        def finish():
            if not ok:
                messagebox.showerror('Error', err)
                self.set_status('Error')
            else:
                messagebox.showinfo('Success', f'Device {idx} set as default')
                self.set_status('Done')
                self.refresh_devices()
            self.set_ui_enabled(True)
        self.after(0, finish)

    def on_double_click(self, event):
        self.on_set_default()


def main():
    app = SwitcherGUI()
    app.mainloop()


if __name__ == '__main__':
    main()
