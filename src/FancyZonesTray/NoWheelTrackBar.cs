using System.Runtime.InteropServices;
using System.Windows.Forms;

namespace FancyZonesTray;

/// <summary>原生 TrackBar 会吃掉滚轮并改自己的值，导致滚面板时误改设置。这里把滚轮转交给父容器。</summary>
internal sealed class NoWheelTrackBar : TrackBar
{
    private const int WM_MOUSEWHEEL = 0x020A;

    protected override void WndProc(ref Message m)
    {
        if (m.Msg == WM_MOUSEWHEEL)
        {
            var parent = Parent;
            if (parent is not null)
            {
                SendMessage(parent.Handle, WM_MOUSEWHEEL, m.WParam, m.LParam);
                return;
            }
        }

        base.WndProc(ref m);
    }

    /// <summary>只有真正拿到键盘焦点后才响应方向键，避免误触。</summary>
    protected override void OnKeyDown(KeyEventArgs e)
    {
        if (e.KeyCode is Keys.Left or Keys.Right or Keys.Up or Keys.Down && !Focused)
        {
            e.Handled = true;
            return;
        }

        base.OnKeyDown(e);
    }

    [DllImport("user32.dll")]
    private static extern IntPtr SendMessage(IntPtr hWnd, int msg, IntPtr wParam, IntPtr lParam);
}
