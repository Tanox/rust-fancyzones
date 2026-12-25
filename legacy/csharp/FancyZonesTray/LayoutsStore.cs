using System.Text.Json.Nodes;

namespace FancyZonesTray;

/// <summary>只读读取布局数据，用于面板里展示"有哪些布局、每块屏在用哪个"。</summary>
internal sealed class LayoutsStore
{
    public sealed record LayoutInfo(string Uuid, string Name, string Type, string Geometry, int AppliedCount, string AppliedTo);

    private static string Dir => FancyZonesSettingsStore.ConfigDir;

    public IReadOnlyList<LayoutInfo> Read()
    {
        var applied = ReadApplied();
        var result = new List<LayoutInfo>();

        foreach (var node in ReadArray("custom-layouts.json", "custom-layouts"))
        {
            result.Add(ToInfo(node, "自定义", applied));
        }

        if (result.Count == 0)
        {
            foreach (var node in ReadArray("default-layouts.json", "default-layouts"))
            {
                result.Add(ToInfo(node, "内置", applied));
            }
        }

        return result
            .OrderByDescending(l => l.AppliedCount)
            .ThenBy(l => l.Name, StringComparer.CurrentCulture)
            .ToList();
    }

    private static LayoutInfo ToInfo(JsonNode node, string origin, Dictionary<string, List<string>> applied)
    {
        var uuid = node["uuid"]?.ToString() ?? string.Empty;
        var name = node["name"]?.ToString() ?? "(未命名)";
        var type = node["type"]?.ToString() ?? "?";
        var info = node["info"] as JsonObject;

        var geometry = type switch
        {
            "grid" => $"{info?["rows"]?.ToString() ?? "?"} 行 × {info?["columns"]?.ToString() ?? "?"} 列",
            "priority-grid" => $"{info?["rows"]?.ToString() ?? "?"} 行 × {info?["columns"]?.ToString() ?? "?"} 列（优先网格）",
            "canvas" => "自由画布",
            "focus" => "专注（1 主 + N 副）",
            _ => type
        };

        applied.TryGetValue(uuid, out var monitors);
        var label = monitors is null || monitors.Count == 0 ? "—" : string.Join("、", monitors.Distinct());

        return new LayoutInfo(uuid, $"{name}（{origin}）", type, geometry, monitors?.Count ?? 0, label);
    }

    private static Dictionary<string, List<string>> ReadApplied()
    {
        var map = new Dictionary<string, List<string>>(StringComparer.OrdinalIgnoreCase);
        foreach (var node in ReadArray("applied-layouts.json", "applied-layouts"))
        {
            var uuid = node["applied-layout"]?["uuid"]?.ToString();
            if (string.IsNullOrEmpty(uuid)) continue;

            var monitor = node["device"]?["monitor"]?.ToString() ?? "?";
            var number = node["device"]?["monitor-number"]?.ToString() ?? "?";
            var name = $"{monitor} #{number}";

            if (!map.TryGetValue(uuid, out var list)) map[uuid] = list = new List<string>();
            list.Add(name);
        }

        return map;
    }

    private static IEnumerable<JsonNode> ReadArray(string fileName, string arrayName)
    {
        var path = Path.Combine(Dir, fileName);
        if (!File.Exists(path)) yield break;

        JsonObject? root;
        try { root = JsonNode.Parse(File.ReadAllText(path)) as JsonObject; }
        catch { yield break; }

        if (root?[arrayName] is not JsonArray array) yield break;
        foreach (var item in array)
        {
            if (item is not null) yield return item;
        }
    }
}
