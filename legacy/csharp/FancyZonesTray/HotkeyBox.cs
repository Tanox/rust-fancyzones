using System.Drawing;
using System.Runtime.InteropServices;
using System.Windows.Forms;

namespace FancyZonesTray;

/// <summary>点击后按下组合键即可录制。Win 键不在 KeyData 里，靠 GetAsyncKeyState 判定。</summary>
internal sealed class HotkeyBox : Control
{
    private const int VK_LWIN = 0x5B;
    private const int VK_RWIN = 0x5C;
    private const int VK_SHIFT = 0x10;
    private const int VK_CONTROL = 0x11;
    private const int VK_MENU = 0x12;

    private bool _capturing;

    public HotkeyBox()
    {
        SetStyle(ControlStyles.Selectable | ControlStyles.UserPaint | ControlStyles.AllPaintingInWmPaint
                 | ControlStyles.OptimizedDoubleBuffer, true);
        TabStop = true;
        Cursor = Cursors.Hand;
        Height = 24;
        Width = 210;
    }

    public bool Win { get; private set; }

    public bool Ctrl { get; private set; }

    public bool Alt { get; private set; }

    public bool Shift { get; private set; }

    /// <summary>Win32 虚拟键码，0 表示未设置。</summary>
    public int Code { get; private set; }

    public event EventHandler? HotkeyChanged;

    public void Load(bool win, bool ctrl, bool alt, bool shift, int code)
    {
        Win = win;
        Ctrl = ctrl;
        Alt = alt;
        Shift = shift;
        Code = code;
        Invalidate();
    }

    public string Describe()
    {
        if (Code == 0) return "未设置";

        var parts = new List<string>();
        if (Win) parts.Add("Win");
        if (Ctrl) parts.Add("Ctrl");
        if (Alt) parts.Add("Alt");
        if (Shift) parts.Add("Shift");
        parts.Add(KeyName(Code));
        return string.Join(" + ", parts);
    }

    private static string KeyName(int code) => code switch
    {
        0xC0 => "`",
        0x21 => "PageUp",
        0x22 => "PageDown",
        0x23 => "End",
        0x24 => "Home",
        0x25 => "Left",
        0x26 => "Up",
        0x27 => "Right",
        0x28 => "Down",
        0x2D => "Insert",
        0x2E => "Delete",
        >= 0x70 and <= 0x87 => $"F{code - 0x6F}",
        >= 0x30 and <= 0x39 => ((char)code).ToString(),
        >= 0x41 and <= 0x5A => ((char)code).ToString(),
        _ => $"VK{code:X2}"
    };

    protected override void OnMouseDown(MouseEventArgs e)
    {
        base.OnMouseDown(e);
        _capturing = true;
        Focus();
        Invalidate();
    }

    protected override void OnLostFocus(EventArgs e)
    {
        base.OnLostFocus(e);
        _capturing = false;
        Invalidate();
    }

    protected override bool IsInputKey(Keys keyData) => true;

    // Ctrl/Alt 组合键会变成菜单键，必须在这里拦下
    protected override bool ProcessCmdKey(ref Message msg, Keys keyData)
    {
        if (!_capturing) return base.ProcessCmdKey(ref msg, keyData);
        HandleKey((int)keyData & 0xFFFF);
        return true;
    }

    protected override void OnKeyDown(KeyEventArgs e)
    {
        base.OnKeyDown(e);
        if (!_capturing) return;
        HandleKey(e.KeyValue);
        e.Handled = true;
        e.SuppressKeyPress = true;
    }

    private void HandleKey(int vk)
    {
        if (vk is VK_SHIFT or VK_CONTROL or VK_MENU or VK_LWIN or VK_RWIN or 0)
        {
            Invalidate(); // 只按下修饰键，继续等待
            return;
        }

        Win = IsDown(VK_LWIN) || IsDown(VK_RWIN);
        Ctrl = IsDown(VK_CONTROL);
        Alt = IsDown(VK_MENU);
        Shift = IsDown(VK_SHIFT);
        Code = vk;
        _capturing = false;
        Invalidate();
        HotkeyChanged?.Invoke(this, EventArgs.Empty);
    }

    private static bool IsDown(int vk) => (GetAsyncKeyState(vk) & 0x8000) != 0;

    protected override void OnPaint(PaintEventArgs e)
    {
        var g = e.Graphics;
        var rect = new Rectangle(0, 0, Width - 1, Height - 1);
        using (var back = new SolidBrush(Enabled ? SystemColors.Window : SystemColors.Control))
        {
            g.FillRectangle(back, rect);
        }

        using (var border = new Pen(_capturing ? Color.FromArgb(0, 120, 215) : SystemColors.ControlDark))
        {
            g.DrawRectangle(border, rect);
        }

        var text = _capturing ? "请按下组合键…" : Describe();
        TextRenderer.DrawText(g, text, Font, new Rectangle(6, 0, Width - 12, Height),
            Code == 0 && !_capturing ? SystemColors.GrayText : SystemColors.ControlText,
            TextFormatFlags.VerticalCenter | TextFormatFlags.Left | TextFormatFlags.EndEllipsis);
    }

    [DllImport("user32.dll")]
    private static extern short GetAsyncKeyState(int vKey);
}
