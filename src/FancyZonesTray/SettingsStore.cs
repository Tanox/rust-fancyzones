using System.Text.Json;
using System.Text.Json.Nodes;

namespace FancyZonesTray;

/// <summary>读写 FancyZones 的 settings.json，保留不属于本工具的键。</summary>
internal sealed class FancyZonesSettingsStore
{
    private static readonly JsonSerializerOptions WriteOptions = new() { WriteIndented = true };

    private readonly JsonObject _root;
    private readonly JsonObject _properties;

    public FancyZonesSettingsStore()
    {
        _root = LoadRoot(out _properties);
    }

    public static string ConfigDir => Path.Combine(
        Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),
        @"Microsoft\PowerToys\FancyZones");

    public static string SettingsFile => Path.Combine(ConfigDir, "settings.json");

    private static JsonObject LoadRoot(out JsonObject properties)
    {
        JsonObject root;
        try
        {
            if (File.Exists(SettingsFile))
            {
                root = JsonNode.Parse(File.ReadAllText(SettingsFile)) as JsonObject ?? new JsonObject();
            }
            else
            {
                root = new JsonObject();
            }
        }
        catch
        {
            root = new JsonObject();
        }

        if (root["properties"] is not JsonObject props)
        {
            props = new JsonObject();
            root["properties"] = props;
        }

        root["name"] ??= "FancyZones";
        root["version"] ??= "1.0";
        properties = props;
        return root;
    }

    private JsonNode? ValueNode(string id)
    {
        return _properties[id] is JsonObject wrapper ? wrapper["value"] : _properties[id];
    }

    public bool GetBool(string id, bool fallback)
    {
        try
        {
            var node = ValueNode(id);
            if (node is null) return fallback;
            return node.GetValueKind() switch
            {
                JsonValueKind.True => true,
                JsonValueKind.False => false,
                JsonValueKind.String => bool.TryParse(node.GetValue<string>(), out var parsed) ? parsed : fallback,
                _ => fallback
            };
        }
        catch
        {
            return fallback;
        }
    }

    public int GetInt(string id, int fallback)
    {
        try
        {
            var node = ValueNode(id);
            if (node is null) return fallback;
            if (node.GetValueKind() == JsonValueKind.Number && node.AsValue().TryGetValue<int>(out var i)) return i;
            return int.TryParse(node.ToString(), out var parsed) ? parsed : fallback;
        }
        catch
        {
            return fallback;
        }
    }

    public string GetString(string id, string fallback)
    {
        try
        {
            var node = ValueNode(id);
            return node?.GetValueKind() switch
            {
                JsonValueKind.String => node.GetValue<string>(),
                null => fallback,
                _ => node.ToString()
            };
        }
        catch
        {
            return fallback;
        }
    }

    public void SetBool(string id, bool value) => SetValue(id, JsonValue.Create(value));

    /// <summary>读热键对象；缺失或不完整时返回 false。</summary>
    public (bool Win, bool Ctrl, bool Alt, bool Shift, int Code) GetHotkey(string id)
    {
        if (ValueNode(id) is not JsonObject hotkey) return (false, false, false, false, 0);

        bool Flag(string name)
        {
            try { return hotkey[name]?.GetValue<bool>() ?? false; } catch { return false; }
        }

        var code = 0;
        try { code = hotkey["code"]?.GetValue<int>() ?? 0; } catch { }
        return (Flag("win"), Flag("ctrl"), Flag("alt"), Flag("shift"), code);
    }

    public void SetHotkey(string id, bool win, bool ctrl, bool alt, bool shift, int code)
    {
        SetValue(id, new JsonObject
        {
            ["win"] = win,
            ["ctrl"] = ctrl,
            ["alt"] = alt,
            ["shift"] = shift,
            ["code"] = code,
            ["key"] = string.Empty
        });
    }

    public void SetInt(string id, int value) => SetValue(id, JsonValue.Create(value));

    public void SetString(string id, string value) => SetValue(id, JsonValue.Create(value));

    private void SetValue(string id, JsonNode? value)
    {
        _properties[id] = new JsonObject { ["value"] = value };
    }

    /// <summary>热键在配置里是对象（win/ctrl/alt/shift/code）。这里只读取用于展示。</summary>
    public string DescribeHotkey(string id)
    {
        if (ValueNode(id) is not JsonObject hotkey) return "未设置";

        var parts = new List<string>();
        if (hotkey["win"]?.GetValue<bool>() == true) parts.Add("Win");
        if (hotkey["ctrl"]?.GetValue<bool>() == true) parts.Add("Ctrl");
        if (hotkey["alt"]?.GetValue<bool>() == true) parts.Add("Alt");
        if (hotkey["shift"]?.GetValue<bool>() == true) parts.Add("Shift");

        var code = 0;
        try { code = hotkey["code"]?.GetValue<int>() ?? 0; } catch { }
        parts.Add(KeyName(code));
        return string.Join(" + ", parts);
    }

    private static string KeyName(int code) => code switch
    {
        0xC0 => "`",
        0x21 => "PageUp",
        0x22 => "PageDown",
        0x25 => "Left",
        0x26 => "Up",
        0x27 => "Right",
        0x28 => "Down",
        >= 0x70 and <= 0x87 => $"F{code - 0x6F}",
        _ => $"VK{code:X2}"
    };

    /// <summary>先备份再原子替换，避免 FileWatcher 读到写了一半的文件。</summary>
    public void Save()
    {
        Directory.CreateDirectory(ConfigDir);

        if (File.Exists(SettingsFile))
        {
            try { File.Copy(SettingsFile, SettingsFile + ".bak", true); } catch { }
        }

        var json = _root.ToJsonString(WriteOptions);
        var temp = SettingsFile + ".tmp";
        File.WriteAllText(temp, json);

        // File.Copy 覆盖原文件会触发修改通知，FancyZones 随即重载设置
        File.Copy(temp, SettingsFile, true);
        File.Delete(temp);
    }
}
