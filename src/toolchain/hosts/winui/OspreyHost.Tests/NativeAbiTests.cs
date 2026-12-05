using System.Runtime.CompilerServices;

namespace Osprey.Host.Tests;

/// <summary>
/// [NATIVE-SHM-OWNERSHIP] The layout fingerprint and every row width are literals in this host that
/// must track the generated native_abi.h exactly: these tests read the header straight from the
/// repository and fail the moment the two drift apart, so a regenerated layout can never be read
/// wrongly in silence.
/// </summary>
public sealed class NativeAbiTests
{
    const string Header = "src/toolchain/compiler/runtime/native_abi.h";

    static string Defined(string name) =>
        File.ReadAllText(Path.Combine(Framework.Root, Header)).Split('\n').Single(line => line.StartsWith($"#define {name}"));

    static long Width(string storage)
    {
        var line = File.ReadAllText(Path.Combine(Framework.Root, Header)).Split('\n')
            .Single(text => text.StartsWith($"TD_SHARED_STORAGE({storage},"));
        return long.Parse(line[(line.IndexOf(',') + 1)..line.IndexOf(')')]);
    }

    /// <summary>The fingerprint the host opens the bridge with is the header's.</summary>
    [Fact]
    public void TheFingerprintTheHostOpensWithIsTheHeaders()
    {
        var line = Defined("TD_SHARED_FINGERPRINT_64");
        Assert.Equal(Bridge.Fingerprint, line[(line.IndexOf('"') + 1)..line.LastIndexOf('"')]);
    }

    /// <summary>Every row the host reads is as wide as the headers say.</summary>
    [Fact]
    public void EveryRowTheHostReadsIsAsWideAsTheHeaders()
    {
        Assert.Equal(Width("SceneShape"), Unsafe.SizeOf<NativeShape>());
        Assert.Equal(Width("ViewRow"), Unsafe.SizeOf<NativeView>());
        Assert.Equal(Width("AskRow"), Unsafe.SizeOf<NativeAsk>());
    }

    static void AssertOffsets<T>(params (int Expected, string Field)[] fields)
    {
        foreach (var (expected, field) in fields)
        {
            Assert.Equal(expected, (int)System.Runtime.InteropServices.Marshal.OffsetOf<T>(field));
        }
    }

    /// <summary>Every row field the host reads is where the header puts it.</summary>
    [Fact]
    public void EveryRowFieldTheHostReadsIsWhereTheHeaderPutsIt()
    {
        AssertOffsets<NativeShape>((0, nameof(NativeShape.Code)), (72, nameof(NativeShape.TextOffset)), (80, nameof(NativeShape.TextLength)));
        AssertOffsets<NativeView>((24, nameof(NativeView.TextOffset)), (120, nameof(NativeView.Flags)), (144, nameof(NativeView.HintLength)));
        AssertOffsets<NativeAsk>((8, nameof(NativeAsk.Number)), (16, nameof(NativeAsk.TextOffset)), (24, nameof(NativeAsk.TextLength)));
    }
}
