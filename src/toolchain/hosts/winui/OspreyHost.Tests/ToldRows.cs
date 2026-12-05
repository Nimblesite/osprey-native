using System.Text;

namespace Osprey.Host.Tests;

/// <summary>Rows laid out exactly as told.ospml writes them: every name and every value in one text run.</summary>
sealed class ToldRows
{
    readonly List<NativeView> rows = [];
    readonly StringBuilder text = new();

    /// <summary>The run's rows, for a frame that also needs scene rows.</summary>
    public NativeView[] Views => [.. rows];

    /// <summary>The run's bytes.</summary>
    public byte[] Text => Encoding.UTF8.GetBytes(text.ToString());

    /// <summary>A drawn frame of these rows, checked as the frame reader checks one.</summary>
    public Shown Read() => RowReaderTests.Read(Views, text: Text);

    /// <summary>A record, or a component when its kind member follows.</summary>
    public int Record(int parent, string hint) => Row(RowKind.Record, parent, hint, 0, 0, 0);

    /// <summary>A named region and its root node.</summary>
    public int Region(string key)
    {
        var region = Record(-1, "region");
        _ = Field(region, "key", key);
        return Record(region, "node");
    }

    /// <summary>A named region and its root node already tagged with <paramref name="kind"/>.</summary>
    public int Region(string key, string kind)
    {
        var node = Region(key);
        _ = Field(node, "kind", kind);
        return node;
    }

    /// <summary>A list of items.</summary>
    public int List(int parent, string hint) => Row(RowKind.List, parent, hint, 0, 0, 0);

    /// <summary>A text value.</summary>
    public int Field(int parent, string hint, string words)
    {
        var at = Words(words);
        return Row(RowKind.Field, parent, hint, at, Encoding.UTF8.GetByteCount(words), RowValue.Text);
    }

    /// <summary>A whole number.</summary>
    public int Count(int parent, string hint, long value) => Row(RowKind.Field, parent, hint, 0, 0, RowValue.Whole, value);

    /// <summary>A real.</summary>
    public int Real(int parent, string hint, double value) => Row(RowKind.Field, parent, hint, 0, 0, RowValue.Real, 0, value);

    /// <summary>A real below zero, its size negated.</summary>
    public int NegativeReal(int parent, string hint, double size) => Row(RowKind.Field, parent, hint, 0, 0, RowValue.NegativeReal, 0, size);

    /// <summary>A flag.</summary>
    public int Flag(int parent, string hint, bool on) => Row(RowKind.Field, parent, hint, 0, 0, RowValue.Flag, on ? 1 : 0);

    long bytes;

    long Words(string words)
    {
        var at = bytes;
        _ = text.Append(words);
        bytes += Encoding.UTF8.GetByteCount(words);
        return at;
    }

    int Row(RowKind kind, int parent, string hint, long wordsAt, long wordsLength, long weight, long ink = 0, double size = 0)
    {
        var hintAt = Words(hint);
        rows.Add(new NativeView((long)kind, parent, -1, wordsAt, wordsLength, ink, 0, size, 0, 0, 0, weight, 0, 0, 0, 0, 0, hintAt, Encoding.UTF8.GetByteCount(hint)));
        return rows.Count - 1;
    }
}
