using System.Drawing;
using System.Windows.Forms;

namespace FancyZonesTray;

internal sealed class SettingsForm : Form
{
    private readonly FancyZonesSettingsStore _store;
    private readonly List<(string Id, CheckBox Box)> _toggles = new();
    private readonly TextBox _excludedApps = new();
    private readonly TrackBar _opacity = new NoWheelTrackBar();
    private readonly Label _opacityValue = new();
    private readonly Panel _highlightPreview = new();
    private readonly HotkeyBox _hotkey = new();
    private readonly ToolTip _tips = new();
    private readonly Panel _scroll = new();
    private string _highlightColor;
    private bool _dirty;

    private static readonly (string Id, string Label, string Tip)[] DragGroup =
    {
        ("fancyzones_shiftDrag", "按住 Shift 才吸附", "关闭后拖动窗口即自动吸附分区，不需要按 Shift"),
        ("fancyzones_mouseSwitch", "鼠标悬停切换窗口", "把鼠标移到别的窗口上就切过去"),
        ("fancyzones_mouseMiddleClickSpanningMultipleZones", "中键跨区（多显示器）", "按中键把窗口拉伸到多个显示器的分区"),
        ("fancyzones_overrideSnapHotkeys", "接管 Win+方向键", "用 Win+方向键按分区移动窗口，覆盖系统自带贴边"),
        ("fancyzones_makeDraggedWindowTransparent", "拖动时窗口透明", "拖动中的窗口半透明，便于看清分区"),
        ("fancyzones_allowChildWindowSnap", "允许子窗口吸附", "对话框等子窗口也能吸附分区"),
        ("fancyzones_disableRoundCornersOnSnap", "吸附后取消圆角", "窗口吸附后变直角"),
    };

    private static readonly (string Id, string Label, string Tip)[] WindowGroup =
    {
        ("fancyzones_zoneSetChange_moveWindows", "切换布局时移动窗口", "换布局后按新分区重新摆放窗口"),
        ("fancyzones_displayOrWorkAreaChange_moveWindows", "分辨率变化时移动窗口", "显示器分辨率或工作区变化后重新摆放"),
        ("fancyzones_appLastZone_moveWindows", "新窗口回到上次分区", "同一程序的新窗口回到它上次所在分区"),
        ("fancyzones_openWindowOnActiveMonitor", "新窗口开在活动显示器", "在鼠标所在显示器打开新窗口"),
        ("fancyzones_restoreSize", "恢复窗口大小", "窗口被移动到不同尺寸分区时恢复原大小"),
        ("fancyzones_moveWindowAcrossMonitors", "跨显示器移动窗口", "Win+Shift+方向键跨屏移动"),
        ("fancyzones_span_zones_across_monitors", "分区跨显示器", "一个分区可以横跨多个显示器"),
        ("fancyzones_show_on_all_monitors", "所有显示器同一布局", "多显示器共用一套布局"),
    };

    private static readonly (string Id, string Label, string Tip)[] SwitchGroup =
    {
        ("fancyzones_quickLayoutSwitch", "快速切换布局", "不打开编辑器即可在多个布局间切换"),
        ("fancyzones_flashZonesOnQuickSwitch", "切换时闪现分区", "快速切换布局时闪一下分区示意"),
        ("fancyzones_mouseWheelLayoutSwitch", "滚轮切换布局", "按 Win 滚鼠标滚轮切换布局"),
        ("fancyzones_windowSwitching", "窗口切换器", "用分区编号在窗口间跳转"),
    };

    private static readonly (string Id, string Label, string Tip)[] AppearanceGroup =
    {
        ("fancyzones_showZoneNumber", "显示分区编号", "分区左上角显示序号"),
        ("fancyzones_systemTheme", "跟随系统主题", "用系统强调色渲染分区"),
    };

    public SettingsForm(FancyZonesSettingsStore store)
    {
        _store = store;
        _highlightColor = store.GetString("fancyzones_zoneHighlightColor", "#0078D7");

        Text = "FancyZones 设置";
        StartPosition = FormStartPosition.CenterScreen;
        FormBorderStyle = FormBorderStyle.Sizable;
        ClientSize = new Size(560, 680);
        MinimumSize = new Size(520, 520);
        Font = new Font("Microsoft YaHei UI", 9F);
        MaximizeBox = false;

        var scroll = _scroll;
        scroll.Dock = DockStyle.Fill;
        scroll.AutoScroll = true;
        scroll.Padding = new Padding(14, 10, 14, 10);

        var groups = new Control[]
        {
            BuildToggleGroup("拖动与吸附", DragGroup),
            BuildToggleGroup("窗口行为", WindowGroup),
            BuildToggleGroup("布局切换", SwitchGroup),
            BuildAppearanceGroup(),
            BuildLayoutsGroup(),
            BuildExcludedGroup()
        };

        // Dock=Top 的控件按加入顺序反向堆叠，故倒序添加；TabIndex 另按视觉顺序指定
        for (var i = groups.Length - 1; i >= 0; i--)
        {
            groups[i].Dock = DockStyle.Top;
            scroll.Controls.Add(groups[i]);
        }

        for (var i = 0; i < groups.Length; i++)
        {
            groups[i].TabIndex = i;
        }

        Controls.Add(scroll);
        Controls.Add(BuildBottomBar());

        // 打开时滚回顶部，避免焦点落在末尾控件上导致界面从中段开始显示
        Shown += (_, _) => BeginInvoke(new Action(() =>
        {
            _scroll.AutoScrollPosition = new Point(0, 0);
            ActiveControl = null;
        }));

        FormClosing += (_, e) =>
        {
            if (_dirty && e.CloseReason == CloseReason.UserClosing)
            {
                var result = MessageBox.Show(this, "设置尚未保存，要保存吗？", "FancyZones 设置",
                    MessageBoxButtons.YesNoCancel, MessageBoxIcon.Question);
                if (result == DialogResult.Cancel) { e.Cancel = true; return; }
                if (result == DialogResult.Yes) Save();
            }
        };
    }

    private GroupBox BuildToggleGroup(string title, (string Id, string Label, string Tip)[] items)
    {
        var group = new GroupBox
        {
            Text = title,
            Height = 42 + (items.Length * 28),
            Margin = new Padding(0, 0, 0, 10),
            Padding = new Padding(10, 4, 10, 6)
        };

        var inner = new FlowLayoutPanel
        {
            Dock = DockStyle.Fill,
            FlowDirection = FlowDirection.TopDown,
            WrapContents = false
        };

        foreach (var (id, label, tip) in items)
        {
            var box = new CheckBox
            {
                Text = label,
                Checked = _store.GetBool(id, false),
                AutoSize = true,
                Margin = new Padding(3, 4, 3, 4)
            };
            _tips.SetToolTip(box, tip);
            box.CheckedChanged += (_, _) => _dirty = true;
            _toggles.Add((id, box));
            inner.Controls.Add(box);
        }

        group.Controls.Add(inner);
        return group;
    }

    private GroupBox BuildAppearanceGroup()
    {
        var group = new GroupBox
        {
            Text = "外观",
            Height = 42 + (2 * 28) + 40 + 48 + 44,
            Margin = new Padding(0, 0, 0, 10),
            Padding = new Padding(10, 4, 10, 6)
        };

        var inner = new FlowLayoutPanel
        {
            Dock = DockStyle.Fill,
            FlowDirection = FlowDirection.TopDown,
            WrapContents = false
        };

        foreach (var (id, label, tip) in AppearanceGroup)
        {
            var box = new CheckBox
            {
                Text = label,
                Checked = _store.GetBool(id, id == "fancyzones_systemTheme"),
                AutoSize = true,
                Margin = new Padding(3, 4, 3, 4)
            };
            _tips.SetToolTip(box, tip);
            box.CheckedChanged += (_, _) => _dirty = true;
            _toggles.Add((id, box));
            inner.Controls.Add(box);
        }

        var colorRow = new FlowLayoutPanel
        {
            FlowDirection = FlowDirection.LeftToRight,
            AutoSize = true,
            Margin = new Padding(3, 6, 3, 4)
        };
        _highlightPreview.Size = new Size(28, 22);
        _highlightPreview.BorderStyle = BorderStyle.FixedSingle;
        _highlightPreview.BackColor = ParseColor(_highlightColor, Color.DodgerBlue);
        _highlightPreview.Margin = new Padding(3, 1, 8, 0);

        var colorButton = new Button { Text = "高亮颜色…", AutoSize = true, Height = 26 };
        colorButton.Click += (_, _) => PickColor();

        colorRow.Controls.Add(new Label { Text = "分区高亮色", AutoSize = true, Margin = new Padding(3, 4, 4, 0) });
        colorRow.Controls.Add(_highlightPreview);
        colorRow.Controls.Add(colorButton);
        inner.Controls.Add(colorRow);

        var opacityRow = new FlowLayoutPanel
        {
            FlowDirection = FlowDirection.LeftToRight,
            AutoSize = true,
            Margin = new Padding(3, 2, 3, 2)
        };
        _opacity.Minimum = 0;
        _opacity.Maximum = 100;
        _opacity.TickFrequency = 10;
        _opacity.Width = 240;
        _opacity.Value = Math.Clamp(_store.GetInt("fancyzones_highlight_opacity", 15), 0, 100);
        _opacity.ValueChanged += (_, _) => { _opacityValue.Text = _opacity.Value + "%"; _dirty = true; };
        _opacityValue.Text = _opacity.Value + "%";
        _opacityValue.AutoSize = true;
        _opacityValue.Margin = new Padding(6, 6, 0, 0);

        opacityRow.Controls.Add(new Label { Text = "高亮不透明度", AutoSize = true, Margin = new Padding(3, 6, 4, 0) });
        opacityRow.Controls.Add(_opacity);
        opacityRow.Controls.Add(_opacityValue);
        inner.Controls.Add(opacityRow);

        var hotkeyRow = new FlowLayoutPanel
        {
            FlowDirection = FlowDirection.LeftToRight,
            AutoSize = true,
            Margin = new Padding(3, 4, 3, 2)
        };
        _hotkey.Font = Font;
        var (hWin, hCtrl, hAlt, hShift, hCode) = _store.GetHotkey("fancyzones_editor_hotkey");
        _hotkey.Load(hWin, hCtrl, hAlt, hShift, hCode);
        _hotkey.HotkeyChanged += (_, _) => _dirty = true;
        hotkeyRow.Controls.Add(new Label { Text = "编辑器热键", AutoSize = true, Margin = new Padding(3, 6, 6, 0) });
        hotkeyRow.Controls.Add(_hotkey);
        hotkeyRow.Controls.Add(new Label
        {
            Text = "（点击后按下组合键）",
            AutoSize = true,
            ForeColor = SystemColors.GrayText,
            Margin = new Padding(8, 6, 0, 0)
        });
        inner.Controls.Add(hotkeyRow);

        group.Controls.Add(inner);
        return group;
    }

    private GroupBox BuildLayoutsGroup()
    {
        var group = new GroupBox
        {
            Text = "布局（双击可打开编辑器）",
            Height = 210,
            Margin = new Padding(0, 0, 0, 10),
            Padding = new Padding(10, 4, 10, 6)
        };

        var list = new ListView
        {
            Dock = DockStyle.Fill,
            View = View.Details,
            FullRowSelect = true,
            MultiSelect = false,
            HeaderStyle = ColumnHeaderStyle.Nonclickable,
            ShowItemToolTips = true
        };
        list.Columns.Add("布局", 150);
        list.Columns.Add("结构", 110);
        list.Columns.Add("用于显示器", 220);

        try
        {
            var layouts = new LayoutsStore().Read();
            if (layouts.Count == 0)
            {
                list.Items.Add(new ListViewItem(new[] { "还没有自定义布局", "", "" }));
            }
            else
            {
                foreach (var layout in layouts)
                {
                    var item = new ListViewItem(new[] { layout.Name, layout.Geometry, layout.AppliedTo })
                    {
                        Tag = layout.Uuid
                    };
                    if (layout.AppliedCount == 0) item.ForeColor = SystemColors.GrayText;
                    item.ToolTipText = string.Join(Environment.NewLine, new[]
                    {
                        layout.Name,
                        layout.Geometry,
                        layout.AppliedCount == 0 ? "当前没有显示器使用这个布局" : "用于：" + layout.AppliedTo
                    });
                    list.Items.Add(item);
                }
            }
        }
        catch (Exception ex)
        {
            list.Items.Add(new ListViewItem(new[] { "读取布局失败：" + ex.Message, "", "" }));
        }

        list.DoubleClick += (_, _) =>
        {
            if (!File.Exists(Path.Combine(AppContext.BaseDirectory, "PowerToys.FancyZonesEditor.exe"))) return;
            System.Diagnostics.Process.Start(new System.Diagnostics.ProcessStartInfo(
                Path.Combine(AppContext.BaseDirectory, "PowerToys.FancyZonesEditor.exe"))
            {
                WorkingDirectory = AppContext.BaseDirectory,
                UseShellExecute = true
            });
        };

        group.Controls.Add(list);
        return group;
    }

    private GroupBox BuildExcludedGroup()
    {
        var group = new GroupBox
        {
            Text = "排除的应用（每行一个 exe 名）",
            Height = 170,
            Margin = new Padding(0, 0, 0, 10),
            Padding = new Padding(10, 4, 10, 6)
        };

        _excludedApps.Multiline = true;
        _excludedApps.ScrollBars = ScrollBars.Vertical;
        _excludedApps.Dock = DockStyle.Fill;
        _excludedApps.Font = new Font("Consolas", 9F);
        // WinForms 多行 TextBox 只认 \r\n，配置文件里用的是 \r，必须统一
        _excludedApps.Text = _store.GetString("fancyzones_excluded_apps", string.Empty)
            .Replace("\r\n", "\n")
            .Replace('\r', '\n')
            .Split('\n', StringSplitOptions.RemoveEmptyEntries)
            .Select(line => line.Trim())
            .Where(line => line.Length > 0)
            .Aggregate(string.Empty, (acc, line) => acc + line + Environment.NewLine)
            .TrimEnd();
        _excludedApps.TextChanged += (_, _) => _dirty = true;

        group.Controls.Add(_excludedApps);
        return group;
    }

    private Panel BuildBottomBar()
    {
        var bar = new Panel { Dock = DockStyle.Bottom, Height = 52, Padding = new Padding(10, 10, 10, 10) };

        var save = new Button { Text = "保存并生效", Width = 110, Height = 30, Dock = DockStyle.Right };
        save.Click += (_, _) => Save();

        var cancel = new Button { Text = "关闭", Width = 80, Height = 30, Dock = DockStyle.Right, Margin = new Padding(8) };
        cancel.Click += (_, _) => Close();

        var openFile = new Button { Text = "打开配置文件", Width = 110, Height = 30, Dock = DockStyle.Left };
        openFile.Click += (_, _) =>
        {
            if (!File.Exists(FancyZonesSettingsStore.SettingsFile))
            {
                MessageBox.Show(this, "还没有 settings.json，先保存一次设置。", "FancyZones 设置");
                return;
            }
            System.Diagnostics.Process.Start(new System.Diagnostics.ProcessStartInfo("explorer.exe",
                $"\"{FancyZonesSettingsStore.SettingsFile}\"") { UseShellExecute = true });
        };

        bar.Controls.Add(save);
        bar.Controls.Add(new Panel { Dock = DockStyle.Right, Width = 8 });
        bar.Controls.Add(cancel);
        bar.Controls.Add(openFile);
        return bar;
    }

    private void PickColor()
    {
        using var dialog = new ColorDialog { Color = ParseColor(_highlightColor, Color.DodgerBlue), FullOpen = true };
        if (dialog.ShowDialog(this) != DialogResult.OK) return;
        _highlightColor = $"#{dialog.Color.R:X2}{dialog.Color.G:X2}{dialog.Color.B:X2}";
        _highlightPreview.BackColor = dialog.Color;
        _dirty = true;
    }

    private static Color ParseColor(string value, Color fallback)
    {
        try { return ColorTranslator.FromHtml(value); }
        catch { return fallback; }
    }

    private void Save()
    {
        try
        {
            foreach (var (id, box) in _toggles) _store.SetBool(id, box.Checked);
            _store.SetString("fancyzones_zoneHighlightColor", _highlightColor);
            _store.SetInt("fancyzones_highlight_opacity", _opacity.Value);

            if (_hotkey.Code != 0)
            {
                _store.SetHotkey("fancyzones_editor_hotkey", _hotkey.Win, _hotkey.Ctrl, _hotkey.Alt, _hotkey.Shift, _hotkey.Code);
            }

            var apps = string.Join("\r", _excludedApps.Text
                .Replace("\r\n", "\n")
                .Split('\n', StringSplitOptions.RemoveEmptyEntries)
                .Select(line => line.Trim())
                .Where(line => line.Length > 0));
            _store.SetString("fancyzones_excluded_apps", apps);

            _store.Save();
            _dirty = false;
            MessageBox.Show(this, "已写入 settings.json，FancyZones 会立即重载，无需重启。", "FancyZones 设置",
                MessageBoxButtons.OK, MessageBoxIcon.Information);
        }
        catch (Exception ex)
        {
            MessageBox.Show(this, "保存失败：" + ex.Message, "FancyZones 设置", MessageBoxButtons.OK, MessageBoxIcon.Error);
        }
    }
}
