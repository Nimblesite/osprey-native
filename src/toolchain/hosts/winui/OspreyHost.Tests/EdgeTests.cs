using System.Runtime.InteropServices;

namespace Osprey.Host.Tests;

/// <summary>
/// [WINUI-HOST-DLL], [UI-STORE] and [WINUI-HOST-CAPABILITIES] at their edges: every refusal names
/// what went wrong. A bridge fault is named by its tag, a library without the bridge is refused, text
/// holding a NUL never crosses the boundary, a store request reaches the store through the
/// capabilities, and a save that cannot be written fails with the reason.
/// </summary>
public sealed class EdgeTests
{
    /// <summary>Every bridge fault is named by its tag, and a status no tag names is named by its number.</summary>
    [Fact]
    public void EveryBridgeFaultIsNamedByItsTag()
    {
        Assert.Equal("an invalid limit", Bridge.Fault(1));
        Assert.Equal("an invalid layout", Bridge.Fault(8));
        Assert.Equal("failed synchronization", Bridge.Fault(13));
        Assert.Equal(13, Enumerable.Range(1, 13).Select(status => Bridge.Fault(status)).Distinct().Count());
        Assert.Equal("error 0", Bridge.Fault(0));
        Assert.Equal("error 14", Bridge.Fault(14));
        Assert.Equal("error -3", Bridge.Fault(-3));
    }

    /// <summary>A library that exports no bridge table is refused before any entry is called.</summary>
    [Fact]
    public void ALibraryWithoutTheBridgeIsRefused()
    {
        var refused = Assert.Throws<HostException>(() => Bridge.Open(NativeLibrary.GetMainProgramHandle()));
        Assert.Contains("exports no osprey_native_bridge", refused.Message, StringComparison.Ordinal);
    }

    /// <summary>A host failure carries its reason and the failure behind it, or none.</summary>
    [Fact]
    public void AHostFailureCarriesItsReasonAndItsCause()
    {
        Assert.False(string.IsNullOrEmpty(new HostException().Message));
        var cause = new IOException("disk gone");
        var failure = new HostException("could not save", cause);
        Assert.Equal(("could not save", cause), (failure.Message, failure.InnerException));
    }

    /// <summary>Text holding a NUL never crosses the boundary, as a slice or as host text.</summary>
    [Fact]
    public void TextHoldingANulNeverCrossesTheBoundary()
    {
        var slice = Assert.Throws<HostException>(() => Slices.Put("edge-nul", "before\0after"));
        Assert.Contains("edge-nul", slice.Message, StringComparison.Ordinal);
        Assert.Null(Slices.Get("edge-nul"));
        _ = Assert.Throws<HostException>(() => new Utf8Text("a\0b"));
    }

    /// <summary>Two copies of text are the same only when they hold one buffer.</summary>
    [Fact]
    public void TwoCopiesAreTheSameOnlyWhenTheyHoldOneBuffer()
    {
        using var first = new Utf8Text("same words");
        using var second = new Utf8Text("same words");
        var again = first;
        Assert.True(first == again);
        Assert.False(first != again);
        Assert.True(first != second);
        Assert.False(first == second);
        object boxed = again;
        Assert.True(first.Equals(boxed));
        Assert.False(first.Equals("same words"));
        Assert.Equal(first.GetHashCode(), again.GetHashCode());
    }

    static Capabilities Host(string? saved) => new(
        new FilePickers(() => Task.FromResult<string?>(null), _ => Task.FromResult<string?>(null), _ => Task.FromResult(saved)),
        new AppStore(Path.Combine(Path.GetTempPath(), "osprey-edge-store")));

    /// <summary>
    /// A store request reaches the store through the capabilities and a name outside it is refused
    /// there; the store refuses a request that is not its own.
    /// </summary>
    [Fact]
    public async Task AStoreRequestReachesTheStoreAndTheStoreKnowsItsOwn()
    {
        foreach (var code in new long[] { 6, 7, 9 })
        {
            var done = await Host(null).Answer(new Ask(code, $"store-{code}", [new AskField(1, 0, "")]));
            Assert.False(done.Ok);
            Assert.Equal(($"store-{code}", "invalid store entry "), (done.Ticket, done.Error));
        }
        var store = new AppStore(Path.Combine(Path.GetTempPath(), "osprey-edge-store"));
        var foreign = store.Answer(new Ask(10, "web", []));
        Assert.Equal(("web", false, "http is not a store request"), (foreign.Ticket, foreign.Ok, foreign.Error));
    }

    /// <summary>A save whose folder does not exist fails with the reason, and a dismissed save writes nothing.</summary>
    [Fact]
    public async Task ASaveThatCannotBeWrittenFailsWithTheReason()
    {
        Slices.Put("edge-staged", "staged text");
        static Ask Save(string ticket) => new(15, ticket, [new AskField(1, 0, "name.txt"), new AskField(2, 0, "edge-staged")]);
        var missing = Path.Combine(Path.GetTempPath(), $"osprey-edge-{Guid.NewGuid():N}", "deeper", "name.txt");
        var failed = await Host(missing).Answer(Save("unwritable"));
        Assert.Equal(("unwritable", false), (failed.Ticket, failed.Ok));
        Assert.False(string.IsNullOrEmpty(failed.Error));
        Assert.False(File.Exists(missing));
        var dismissed = await Host(null).Answer(Save("dismissed"));
        Assert.Equal(("dismissed", true, ""), (dismissed.Ticket, dismissed.Ok, dismissed.Result));
    }

    /// <summary>A run whose executable does not exist fails with the reason it could not start.</summary>
    [Fact]
    public async Task ARunWhoseExecutableDoesNotExistFailsWithTheReason()
    {
        var missing = Path.Combine(Path.GetTempPath(), $"osprey-edge-{Guid.NewGuid():N}", "no-such-program");
        var done = await Processes.Run("absent", new Ask(1, "absent", [new AskField(1, 0, missing), new AskField(3, 1000, ""), new AskField(4, 1024, ""), new AskField(6, 0, "out")]));
        Assert.Equal(("absent", false), (done.Ticket, done.Ok));
        Assert.False(string.IsNullOrEmpty(done.Error));
        Assert.Null(Slices.Get("out-absent"));
    }

    /// <summary>A header no request or body can carry is refused by name, and a fetch that holds one fails with that reason.</summary>
    [Fact]
    public async Task AHeaderNoRequestCanCarryIsRefusedByName()
    {
        var ask = new Ask(10, "web", [new AskField(1, 0, "GET"), new AskField(2, 0, "https://example.invalid/"), new AskField(3, 0, "Bad Name:"), new AskField(3, 0, "value")]);
        var refused = Assert.Throws<HostException>(() => Network.Outgoing(new Uri("https://example.invalid/"), ask));
        Assert.Equal("The header Bad Name: cannot be sent", refused.Message);
        var done = await Network.Fetch("web", ask, TestContext.Current.CancellationToken);
        Assert.Equal(("web", false, "The header Bad Name: cannot be sent"), (done.Ticket, done.Ok, done.Error));
    }
}
