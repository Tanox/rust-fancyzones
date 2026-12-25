using System.Diagnostics;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Runtime.InteropServices;
using System.Windows.Forms;

namespace FancyZonesTray;

internal sealed class TrayContext : ApplicationContext
{
    private readonly string _dir = AppContext.BaseDirectory;
    private readonly NotifyIcon _icon;
    private readonly ToolStripMenuItem _autoStartItem;
    private SettingsForm? _settingsForm;
    private Process? _fzProcess;
    private DateTime _lastStart = DateTime.MinValue;

    public TrayContext(bool openSettings = false)
    {
        _autoStartItem = new ToolStripMenuItem("开机自启", null, OnToggleAutoStart)
        {
            Checked = File.Exists(StartupShortcutPath())
        };

        var menu = new ContextMenuStrip();
        menu.Items.Add(new ToolStripMenuItem("打开布局编辑器", null, (_, _) => OpenEditor()) { Font = new Font(menu.Font, FontStyle.Bold) });
        menu.Items.Add(new ToolStripMenuItem("设置…", null, (_, _) => OpenSettings()));
        menu.Items.Add(new ToolStripMenuItem("重启 FancyZones", null, (_, _) => { StopFz(); StartFz(); }));
        menu.Items.Add(new ToolStripMenuItem("打开配置目录", null, (_, _) => OpenConfigFolder()));
        menu.Items.Add(new ToolStripSeparator());
        menu.Items.Add(_autoStartItem);
        menu.Items.Add(new ToolStripSeparator());
        menu.Items.Add(new ToolStripMenuItem("退出", null, (_, _) => ExitApp()));

        _icon = new NotifyIcon
        {
            Icon = TrayIcon.Build(),
            Text = "FancyZones",
            Visible = true,
            ContextMenuStrip = menu
        };
        _icon.DoubleClick += (_, _) => OpenEditor();

        EnsureAutoStartShortcut();
        StartFz();

        if (openSettings)
        {
            // 消息循环尚未启动，直接 Show() 会出现窗口已创建但不可见的情况
            var timer = new System.Windows.Forms.Timer { Interval = 250 };
            timer.Tick += (_, _) =>
            {
                timer.Stop();
                timer.Dispose();
                OpenSettings();
            };
            timer.Start();
        }
    }

    private static string EditorPath => Path.Combine(AppContext.BaseDirectory, "PowerToys.FancyZonesEditor.exe");

    private static string FzPath => Path.Combine(AppContext.BaseDirectory, "PowerToys.FancyZones.exe");

    private static string StartupShortcutPath() =>
        Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.Startup), "FancyZones.lnk");

    public void StartFz()
    {
        if (!File.Exists(FzPath))
        {
            _icon.ShowBalloonTip(5000, "找不到 PowerToys.FancyZones.exe",
                $"请把本程序放在 FancyZones 独立版同一目录。当前目录：{_dir}", ToolTipIcon.Error);
            return;
        }

        if (Process.GetProcessesByName("PowerToys.FancyZones").Length > 0) return;

        try
        {
            // WorkingDirectory 必须指向程序目录：主程序用 ShellExecuteEx 按文件名拉起编辑器
            _fzProcess = Process.Start(new ProcessStartInfo(FzPath)
            {
                WorkingDirectory = _dir,
                UseShellExecute = true
            });
            _lastStart = DateTime.Now;
        }
        catch (Exception ex)
        {
            _icon.ShowBalloonTip(5000, "FancyZones 启动失败", ex.Message, ToolTipIcon.Error);
        }
    }

    private void StopFz()
    {
        foreach (var p in Process.GetProcessesByName("PowerToys.FancyZones"))
        {
            try { p.Kill(); p.WaitForExit(3000); } catch { }
        }
        Thread.Sleep(300);
    }

    private void OpenEditor()
    {
        if (Process.GetProcessesByName("PowerToys.FancyZones").Length == 0) StartFz();
        if ((DateTime.Now - _lastStart).TotalMilliseconds < 800) Thread.Sleep(800);

        if (!File.Exists(EditorPath))
        {
            _icon.ShowBalloonTip(5000, "找不到编辑器", $"缺少 {EditorPath}", ToolTipIcon.Error);
            return;
        }

        try
        {
            Process.Start(new ProcessStartInfo(EditorPath) { WorkingDirectory = _dir, UseShellExecute = true });
        }
        catch (Exception ex)
        {
            _icon.ShowBalloonTip(5000, "编辑器启动失败", ex.Message, ToolTipIcon.Error);
        }
    }

    private void OpenSettings()
    {
        if (_settingsForm is { IsDisposed: false })
        {
            _settingsForm.Activate();
            return;
        }

        _settingsForm = new SettingsForm(new FancyZonesSettingsStore());
        _settingsForm.FormClosed += (_, _) => _settingsForm = null;
        _settingsForm.StartPosition = FormStartPosition.CenterScreen;
        _settingsForm.Show();
        _settingsForm.BringToFront();
        _settingsForm.Activate();
    }

    private void OpenConfigFolder()
    {
        Directory.CreateDirectory(FancyZonesSettingsStore.ConfigDir);
        Process.Start(new ProcessStartInfo("explorer.exe",
            $"\"{FancyZonesSettingsStore.ConfigDir}\"") { UseShellExecute = true });
    }

    private void EnsureAutoStartShortcut()
    {
        var exe = Path.Combine(_dir, "FancyZonesTray.exe");
        var path = StartupShortcutPath();

        if (File.Exists(path))
        {
            // 程序搬过目录时旧快捷方式会指向已经不存在的位置，需要重建
            if (string.Equals(TrayIcon.ReadShortcutTarget(path), exe, StringComparison.OrdinalIgnoreCase))
            {
                _autoStartItem.Checked = true;
                return;
            }

            try { File.Delete(path); } catch { }
        }

        if (TrayIcon.TryCreateShortcut(exe, _dir)) _autoStartItem.Checked = true;
    }

    private void OnToggleAutoStart(object? sender, EventArgs e)
    {
        var path = StartupShortcutPath();
        if (File.Exists(path))
        {
            File.Delete(path);
            _autoStartItem.Checked = false;
        }
        else if (TrayIcon.TryCreateShortcut(Path.Combine(_dir, "FancyZonesTray.exe"), _dir))
        {
            _autoStartItem.Checked = true;
        }
    }

    private void ExitApp()
    {
        var result = MessageBox.Show("同时关闭 FancyZones 吗？", "退出 FancyZones",
            MessageBoxButtons.YesNoCancel, MessageBoxIcon.Question);
        if (result == DialogResult.Cancel) return;
        if (result == DialogResult.Yes) StopFz();

        _icon.Visible = false;
        _icon.Dispose();
        ExitThread();
    }
}

internal static class TrayIcon
{
    public static Icon Build()
    {
        var bmp = new Bitmap(32, 32);
        using (var g = Graphics.FromImage(bmp))
        {
            g.SmoothingMode = SmoothingMode.AntiAlias;
            g.Clear(Color.Transparent);
            using var bg = new SolidBrush(Color.FromArgb(255, 32, 32, 32));
            FillRounded(g, bg, new Rectangle(1, 1, 30, 30), 6);
            using var bar = new SolidBrush(Color.FromArgb(255, 0, 120, 215));
            g.FillRectangle(bar, 6, 6, 8, 20);
            g.FillRectangle(bar, 17, 6, 9, 9);
            g.FillRectangle(bar, 17, 18, 9, 8);
        }

        var handle = bmp.GetHicon();
        var icon = (Icon)Icon.FromHandle(handle).Clone();
        DestroyIcon(handle);
        bmp.Dispose();
        return icon;
    }

    private static void FillRounded(Graphics g, Brush brush, Rectangle rect, int radius)
    {
        using var path = new GraphicsPath();
        int d = radius * 2;
        path.AddArc(rect.X, rect.Y, d, d, 180, 90);
        path.AddArc(rect.Right - d, rect.Y, d, d, 270, 90);
        path.AddArc(rect.Right - d, rect.Bottom - d, d, d, 0, 90);
        path.AddArc(rect.X, rect.Bottom - d, d, d, 90, 90);
        path.CloseFigure();
        g.FillPath(brush, path);
    }

    public static string? ReadShortcutTarget(string shortcutPath)
    {
        try
        {
            var shellType = Type.GetTypeFromProgID("WScript.Shell");
            if (shellType is null) return null;

            object shell = Activator.CreateInstance(shellType)!;
            object lnk = shellType.InvokeMember("CreateShortcut", System.Reflection.BindingFlags.InvokeMethod,
                null, shell, new object[] { shortcutPath })!;
            var target = lnk.GetType()
                .InvokeMember("TargetPath", System.Reflection.BindingFlags.GetProperty, null, lnk, null) as string;

            Marshal.FinalReleaseComObject(lnk);
            Marshal.FinalReleaseComObject(shell);
            return target;
        }
        catch
        {
            return null;
        }
    }

    public static bool TryCreateShortcut(string exe, string workingDir)
    {
        try
        {
            var target = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.Startup), "FancyZones.lnk");
            var shellType = Type.GetTypeFromProgID("WScript.Shell");
            if (shellType is null) return false;

            object shell = Activator.CreateInstance(shellType)!;
            object lnk = shellType.InvokeMember("CreateShortcut", System.Reflection.BindingFlags.InvokeMethod,
                null, shell, new object[] { target })!;
            var t = lnk.GetType();
            void Set(string name, string value) => t.InvokeMember(name, System.Reflection.BindingFlags.SetProperty, null, lnk, new object[] { value });

            Set("TargetPath", exe);
            Set("WorkingDirectory", workingDir);
            Set("IconLocation", exe + ",0");
            Set("Description", "FancyZones");
            t.InvokeMember("Save", System.Reflection.BindingFlags.InvokeMethod, null, lnk, null);

            Marshal.FinalReleaseComObject(lnk);
            Marshal.FinalReleaseComObject(shell);
            return true;
        }
        catch
        {
            return false;
        }
    }

    [DllImport("user32.dll", SetLastError = true)]
    private static extern bool DestroyIcon(IntPtr handle);
}
