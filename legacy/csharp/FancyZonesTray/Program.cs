using System.Runtime.InteropServices;
using System.Windows.Forms;

namespace FancyZonesTray;

internal static class Program
{
    private const string MutexName = @"Local\FancyZonesTray_SingleInstance";

    [STAThread]
    private static void Main(string[] args)
    {
        if (args.Any(a => a.StartsWith("--", StringComparison.Ordinal)))
        {
            // GUI 子系统进程天生没有控制台，从命令行调用时要挂到父进程控制台才看得见输出。
            // 但 stdout 被重定向（管道、`>`）时绝不能 AttachConsole —— 那会绕开管道直接写控制台，
            // 调用方拿到的是空字符串，脚本化验收会误判成「没有布局」。
            if (!Console.IsOutputRedirected && GetConsoleWindow() == IntPtr.Zero) AttachConsole(-1);
            try { Console.OutputEncoding = System.Text.Encoding.UTF8; } catch { }
            if (RunCli(args)) return;
        }

        using var mutex = new Mutex(true, MutexName, out bool isNew);
        if (!isNew) return;

        ApplicationConfiguration.Initialize();
        try { Application.SetColorMode(SystemColorMode.System); } catch { }
        Application.Run(new TrayContext(args.Contains("--settings")));
    }

    /// <summary>命令行模式，便于脚本化改设置或排查当前值。</summary>
    private static bool RunCli(string[] args)
    {
        var store = new FancyZonesSettingsStore();

        if (args.Contains("--get"))
        {
            Console.WriteLine($"配置文件: {FancyZonesSettingsStore.SettingsFile}");
            foreach (var id in new[]
                     {
                         "fancyzones_shiftDrag",
                         "fancyzones_overrideSnapHotkeys",
                         "fancyzones_quickLayoutSwitch",
                         "fancyzones_showZoneNumber",
                         "fancyzones_highlight_opacity",
                         "fancyzones_zoneHighlightColor",
                         "fancyzones_editor_hotkey",
                         "fancyzones_excluded_apps"
                     })
            {
                var value = id.EndsWith("hotkey", StringComparison.Ordinal)
                    ? store.DescribeHotkey(id)
                    : id.EndsWith("opacity", StringComparison.Ordinal)
                        ? store.GetInt(id, 0).ToString()
                        : id.EndsWith("Color", StringComparison.Ordinal)
                            ? store.GetString(id, string.Empty)
                            : id.EndsWith("excluded_apps", StringComparison.Ordinal)
                                ? store.GetString(id, string.Empty).Replace('\r', '|')
                                : store.GetBool(id, false).ToString();
                Console.WriteLine($"  {id} = {value}");
            }
            return true;
        }

        var sets = new List<string>();
        for (var i = 0; i < args.Length; i++)
        {
            var arg = args[i];
            if (arg == "--set" && i + 1 < args.Length && args[i + 1].Contains('='))
            {
                sets.Add(args[++i]);
            }
            else if (arg.StartsWith("--set=", StringComparison.Ordinal))
            {
                sets.Add(arg["--set=".Length..]);
            }
        }

        if (sets.Count > 0)
        {
            foreach (var body in sets)
            {
                var idx = body.IndexOf('=');
                if (idx <= 0) { Console.WriteLine($"忽略无效参数: {body}"); continue; }

                var key = body[..idx].Trim();
                var raw = body[(idx + 1)..].Trim();

                if (bool.TryParse(raw, out var b) && !key.EndsWith("Color", StringComparison.Ordinal)) store.SetBool(key, b);
                else if (int.TryParse(raw, out var i)) store.SetInt(key, i);
                else store.SetString(key, raw);
                Console.WriteLine($"  {key} := {raw}");
            }

            store.Save();
            Console.WriteLine("已保存，FancyZones 会自动重载。");
            return true;
        }

        var hotkeyArg = args.FirstOrDefault(a => a.StartsWith("--sethotkey", StringComparison.Ordinal));
        if (hotkeyArg is not null)
        {
            var value = hotkeyArg.Contains('=')
                ? hotkeyArg[(hotkeyArg.IndexOf('=') + 1)..]
                : args.SkipWhile(a => a != hotkeyArg).Skip(1).FirstOrDefault();

            if (string.IsNullOrWhiteSpace(value))
            {
                Console.WriteLine("用法：--sethotkey win+shift+192  或  --sethotkey=ctrl+alt+K");
                return true;
            }

            var tokens = value.Split('+', StringSplitOptions.RemoveEmptyEntries);
            bool win = false, ctrl = false, alt = false, shift = false;
            var code = 0;

            foreach (var token in tokens)
            {
                switch (token.Trim().ToLowerInvariant())
                {
                    case "win": win = true; break;
                    case "ctrl": ctrl = true; break;
                    case "alt": alt = true; break;
                    case "shift": shift = true; break;
                    default:
                        code = ParseKeyToken(token.Trim());
                        break;
                }
            }

            if (code == 0)
            {
                Console.WriteLine("无法识别按键，示例：--sethotkey win+shift+`");
                return true;
            }

            store.SetHotkey("fancyzones_editor_hotkey", win, ctrl, alt, shift, code);
            store.Save();
            Console.WriteLine($"编辑器热键已设为 {store.DescribeHotkey("fancyzones_editor_hotkey")}");
            return true;
        }

        if (args.Contains("--layouts"))
        {
            var layouts = new LayoutsStore().Read();
            if (layouts.Count == 0) Console.WriteLine("还没有自定义布局");
            foreach (var layout in layouts)
            {
                Console.WriteLine($"  {layout.Name,-24} {layout.Geometry,-22} 用于: {layout.AppliedTo}");
            }
            return true;
        }

        if (args.Contains("--path"))
        {
            Console.WriteLine(FancyZonesSettingsStore.SettingsFile);
            return true;
        }

        return false;
    }

    private static int ParseKeyToken(string token)
    {
        var named = token switch
        {
            "`" or "oem_3" or "~" => 0xC0,
            "pageup" or "pgup" => 0x21,
            "pagedown" or "pgdn" => 0x22,
            "home" => 0x24,
            "end" => 0x23,
            "insert" or "ins" => 0x2D,
            "delete" or "del" => 0x2E,
            "left" => 0x25,
            "up" => 0x26,
            "right" => 0x27,
            "down" => 0x28,
            "space" => 0x20,
            _ => 0
        };
        if (named != 0) return named;

        if (token.Length == 1 && char.IsLetter(token[0])) return char.ToUpperInvariant(token[0]);
        if (token.Length == 1 && char.IsDigit(token[0])) return token[0];

        if (token.StartsWith('f') && int.TryParse(token[1..], out var fn) && fn is >= 1 and <= 24) return 0x6F + fn;
        if (token.StartsWith("0x", StringComparison.OrdinalIgnoreCase) && int.TryParse(token[2..], System.Globalization.NumberStyles.HexNumber, null, out var hex)) return hex;
        if (int.TryParse(token, out var dec)) return dec;
        return 0;
    }

    [DllImport("kernel32.dll", SetLastError = true)]
    private static extern bool AttachConsole(int processId);

    [DllImport("kernel32.dll")]
    private static extern IntPtr GetConsoleWindow();
}
