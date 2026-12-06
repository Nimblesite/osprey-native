using System.Runtime.Versioning;
using System.Text.Json;

namespace Osprey.Host.Tests;

/// <summary>
/// What the WinUI host's test suites share: a capability asked through a host and read back from
/// the slice it wrote.
/// </summary>
static class TestSupport
{
    /// <summary>
    /// Answers <paramref name="ask"/> through a host: it succeeds with the raw JSON
    /// <paramref name="result"/>, its one slice write is named <paramref name="key"/>, and that
    /// slice is returned parsed for the caller to dispose.
    /// </summary>
    [SupportedOSPlatform("windows")]
    public static async Task<JsonDocument> Written(Ask ask, string key, string result)
    {
        var done = await CapabilitiesTests.Host().Answer(ask);
        Assert.True(done.Ok, done.Error);
        Assert.Equal(result, done.Result);
        var written = Assert.Single(done.Writes);
        Assert.Equal(key, written.Key);
        return JsonDocument.Parse(written.Text);
    }
}
