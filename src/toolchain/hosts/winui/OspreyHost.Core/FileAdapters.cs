using System.Text;
using System.Text.Json;

namespace Osprey.Host;

/// <summary>
/// Bounded directory listings and strict UTF-8 regular-file reads ([WINUI-HOST-CAPABILITIES],
/// [UI-EFFECTS]): no recursive traversal, no interpretation, and symlinks are refused on text reads.
/// </summary>
public static class FileAdapters
{
    static readonly UTF8Encoding StrictUtf8 = new(encoderShouldEmitUTF8Identifier: false, throwOnInvalidBytes: true);

    /// <summary>Lists immediate children of each requested directory up to its entry limit into the named slice.</summary>
    public static Completion ListDirectories(string ticket, Ask ask)
    {
        ArgumentNullException.ThrowIfNull(ask);
        if (!TryBounds(ask, "list-directories", out var limit, out var slice, out var problem))
        {
            return Completion.Failed(ticket, problem);
        }
        var paths = ask.Texts(1);
        var json = Docs.Members(writer => WriteListings(writer, paths, limit));
        return Completion.Done(ticket, "{}", new SliceWrite(slice, json));
    }

    /// <summary>Reads each requested regular file up to its byte limit as strict UTF-8 into the named slice.</summary>
    public static Completion ReadTexts(string ticket, Ask ask)
    {
        ArgumentNullException.ThrowIfNull(ask);
        if (!TryBounds(ask, "read-texts", out var limit, out var slice, out var problem))
        {
            return Completion.Failed(ticket, problem);
        }
        var paths = ask.Texts(1);
        var json = Docs.Members(writer => WriteTexts(writer, paths, limit));
        return Completion.Done(ticket, "{}", new SliceWrite(slice, json));
    }

    static bool TryBounds(Ask ask, string kind, out int limit, out string slice, out string problem)
    {
        var raw = ask.Number(2);
        if (raw is < 0 or > int.MaxValue)
        {
            (limit, slice, problem) = (0, "", $"{kind} has no valid limit");
            return false;
        }
        var target = ask.Text(3);
        if (string.IsNullOrEmpty(target))
        {
            (limit, slice, problem) = (0, "", $"{kind} has no valid slice");
            return false;
        }
        (limit, slice, problem) = ((int)raw, target, "");
        return true;
    }

    static void WriteListings(Utf8JsonWriter writer, IReadOnlyList<string> paths, int limit)
    {
        writer.WriteStartArray("paths");
        foreach (var path in paths)
        {
            WriteListing(writer, path, limit);
        }
        writer.WriteEndArray();
    }

    static void WriteListing(Utf8JsonWriter writer, string path, int limit)
    {
        writer.WriteStartObject();
        writer.WriteString("path", path);
        try
        {
            var (entries, truncated) = ReadEntries(path, limit);
            writer.WriteString("error", "");
            writer.WriteBoolean("missing", false);
            writer.WriteBoolean("truncated", truncated);
            WriteEntries(writer, entries);
        }
        catch (Exception error) when (error is IOException or UnauthorizedAccessException or ArgumentException or NotSupportedException)
        {
            var missing = error is DirectoryNotFoundException && !File.Exists(path);
            writer.WriteString("error", missing ? "" : error.Message);
            writer.WriteBoolean("missing", missing);
            writer.WriteBoolean("truncated", false);
            writer.WriteStartArray("entries");
            writer.WriteEndArray();
        }
        writer.WriteEndObject();
    }

    static (List<string> Entries, bool Truncated) ReadEntries(string path, int limit)
    {
        var entries = new List<string>();
        foreach (var child in Directory.EnumerateFileSystemEntries(path))
        {
            if (entries.Count == limit)
            {
                return (entries, true);
            }
            entries.Add(child);
        }
        return (entries, false);
    }

    static void WriteEntries(Utf8JsonWriter writer, List<string> entries)
    {
        writer.WriteStartArray("entries");
        foreach (var child in entries)
        {
            WriteEntry(writer, child);
        }
        writer.WriteEndArray();
    }

    static void WriteEntry(Utf8JsonWriter writer, string child)
    {
        var name = Path.GetFileName(child);
        var (directory, link, hidden) = InspectEntry(child, name);
        writer.WriteStartObject();
        writer.WriteString("name", name);
        writer.WriteString("path", child);
        writer.WriteBoolean("directory", directory);
        writer.WriteBoolean("link", link);
        writer.WriteBoolean("hidden", hidden);
        writer.WriteEndObject();
    }

    static (bool Directory, bool Link, bool Hidden) InspectEntry(string child, string name)
    {
        var link = new FileInfo(child).LinkTarget is not null;
        var directory = Directory.Exists(child);
        var hidden = name.StartsWith('.');
        if (!hidden && !link)
        {
            hidden = (File.GetAttributes(child) & FileAttributes.Hidden) != 0;
        }
        return (directory, link, hidden);
    }

    static void WriteTexts(Utf8JsonWriter writer, IReadOnlyList<string> paths, int limit)
    {
        writer.WriteStartArray("files");
        foreach (var path in paths)
        {
            WriteText(writer, path, limit);
        }
        writer.WriteEndArray();
    }

    static void WriteText(Utf8JsonWriter writer, string path, int limit)
    {
        writer.WriteStartObject();
        writer.WriteString("path", path);
        var (text, error) = ReadTextFile(path, limit);
        writer.WriteString("error", error);
        writer.WriteString("text", text);
        writer.WriteEndObject();
    }

    static (string Text, string Error) ReadTextFile(string path, int limit)
    {
        try
        {
            return new FileInfo(path).LinkTarget is not null
                || (File.GetAttributes(path) & (FileAttributes.Directory | FileAttributes.ReparsePoint)) != 0
                ? ("", $"{path} is not a regular file")
                : DecodeBounded(path, limit);
        }
        catch (Exception error) when (error is IOException or UnauthorizedAccessException or ArgumentException or NotSupportedException)
        {
            return ("", error.Message);
        }
    }

    static (string Text, string Error) DecodeBounded(string path, int limit)
    {
        using var stream = new FileStream(path, FileMode.Open, FileAccess.Read, FileShare.ReadWrite);
        using var buffer = new MemoryStream();
        var chunk = new byte[(int)Math.Min(8192L, (long)limit + 1)];
        var total = 0L;
        while (true)
        {
            var read = stream.Read(chunk, 0, chunk.Length);
            if (read == 0)
            {
                break;
            }
            total += read;
            if (total > limit)
            {
                return ("", $"file exceeds limit {limit}");
            }
            buffer.Write(chunk, 0, read);
        }
        try
        {
            return (StrictUtf8.GetString(buffer.GetBuffer(), 0, (int)buffer.Length), "");
        }
        catch (DecoderFallbackException)
        {
            return ("", $"{path} is not valid UTF-8");
        }
    }
}
