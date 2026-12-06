using System.Runtime.Versioning;
using static Osprey.Host.Tests.CapabilitiesTests;

namespace Osprey.Host.Tests;

/// <summary>[UI-EFFECTS-PROCESS] Long-lived processes: sessions exchange bounded lines, named children take input, write output and end, and every refusal names its cause.</summary>
[SupportedOSPlatform("windows")]
public sealed class ProcessTests
{
    static Ask Process(long code, string ticket, params AskField[] fields) => Asked(code, ticket, fields);

    // Opens a process session running the `worker` fields, answering the key its exchanges name.
    static async Task<string> Session(Capabilities host, params AskField[] worker)
    {
        var opened = await host.Answer(Process(11, "open", [Text(1, "process"), Text(2, "session-open"), .. worker]));
        Assert.True(opened.Ok, opened.Error);
        return Docs.Text(Receipt(opened), "session");
    }

    // An exchange with the session under `key`: `input` is written, and its reply bounded by `limit` and `timeout`.
    static Ask Exchange(string key, string input, long limit = 100, long timeout = 5_000) => Process(11, "exchange", Text(1, "process"), Text(2, "session-exchange"),
        Text(3, "session"), Text(3, key), Text(3, "stdinText"), Text(3, input), Number(4, timeout), Number(5, limit));

    // A line written to the child named `name`.
    static Ask Write(string name, string line) => Process(23, "write", Text(1, name), Text(2, line));

    // A cmd.exe started under `name`, quietly.
    static Ask Cmd(string name) => Process(22, "start", Text(1, Path.Combine(Environment.SystemDirectory, "cmd.exe")), Text(2, "/d"), Text(2, "/q"), Text(4, name));

    /// <summary>A process session exchanges bounded lines and closes its worker.</summary>
    [Fact]
    public async Task AProcessSessionExchangesBoundedLinesAndClosesItsWorker()
    {
        var host = CapabilitiesTests.Host();
        var windows = OperatingSystem.IsWindows();
        var executable = windows ? Path.Combine(Environment.SystemDirectory, @"WindowsPowerShell\v1.0\powershell.exe") : "/bin/cat";
        const string echo = "while ($null -ne ($line = [Console]::ReadLine())) { [Console]::WriteLine($line) }";
        AskField[] arguments = windows
            ? [Text(3, "argv"), Text(3, "-NoProfile"), Text(3, "argv"), Text(3, "-NonInteractive"), Text(3, "argv"), Text(3, "-Command"), Text(3, "argv"), Text(3, echo)]
            : [];
        var key = await Session(host, [Text(3, "executable"), Text(3, executable), .. arguments]);
        Assert.NotEmpty(key);
        // The first exchange's budget also covers the child's start-up: a cold powershell.exe on a loaded
        // runner takes longer than 5 s to reach ReadLine, so it gets the 60 s ceiling and the warm one 5 s.
        foreach (var (line, timeout) in new[] { ("first", 60_000L), ("second", 5_000L) })
        {
            var reply = await host.Answer(Exchange(key, line, timeout: timeout));
            Assert.True(reply.Ok, reply.Error);
            Assert.Equal(line, Docs.Text(Receipt(reply), "output"));
        }
        Assert.False((await host.Answer(Exchange(key, "echo ignored\necho extra"))).Ok);
        Assert.False((await host.Answer(Exchange(key, "echo too long", 2))).Ok);
        Assert.False((await host.Answer(Exchange(key, "echo closed"))).Ok);
        Assert.Equal("Invalid process session limits", (await host.Answer(Exchange(key, "echo limits", timeout: 0))).Error);
        var closed = await host.Answer(Process(11, "close", Text(1, "process"), Text(2, "session-close"), Text(3, "session"), Text(3, key)));
        Assert.True(closed.Ok, closed.Error);
        var unsupported = await host.Answer(Process(11, "odd", Text(1, "process"), Text(2, "session-rename")));
        Assert.Equal((false, "Unsupported process session operation"), (unsupported.Ok, unsupported.Error));
    }

    /// <summary>A session whose worker ends before it answers fails naming the exit, never hangs.</summary>
    [Fact]
    public async Task ASessionWhoseWorkerEndsFailsNamingItsExit()
    {
        var host = CapabilitiesTests.Host();
        var windows = OperatingSystem.IsWindows();
        AskField[] worker = windows
            ? [Text(3, "executable"), Text(3, Path.Combine(Environment.SystemDirectory, "cmd.exe")), Text(3, "argv"), Text(3, "/d"), Text(3, "argv"), Text(3, "/c"), Text(3, "argv"), Text(3, "exit 3")]
            : [Text(3, "executable"), Text(3, "/bin/sh"), Text(3, "argv"), Text(3, "-c"), Text(3, "argv"), Text(3, "exit 3")];
        var key = await Session(host, worker);
        var reply = await host.Answer(Exchange(key, "anyone there", timeout: 10_000));
        Assert.False(reply.Ok);
        Assert.True(reply.Error.Contains("exited with status 3", StringComparison.Ordinal) || reply.Error.Contains("stopped reading", StringComparison.Ordinal), reply.Error);
    }

    // Reads the child named `name` until `done` holds for all its output so far and whether it has exited.
    static async Task<(string Output, bool Exited, long Status)> ReadUntil(Capabilities host, string name, Func<string, bool, bool> done)
    {
        var output = "";
        for (var tries = 0; tries < 100; tries++)
        {
            var read = await host.Answer(Process(24, "read", Text(1, name), Number(2, 4096), Number(3, 200)));
            Assert.True(read.Ok, read.Error);
            var result = Receipt(read);
            output += Docs.Text(result, "output");
            if (done(output, Docs.Flag(result, "exited")))
            {
                return (output, Docs.Flag(result, "exited"), Docs.Number(result, "status"));
            }
        }
        throw new Xunit.Sdk.XunitException($"{name} never answered; it wrote {output}");
    }

    /// <summary>A child takes input, writes output, sees its environment and reports its exit.</summary>
    [Fact]
    public async Task AChildTakesInputWritesOutputSeesItsEnvironmentAndReportsItsExit()
    {
        Assert.SkipUnless(OperatingSystem.IsWindows(), "the child is cmd.exe");
        var host = CapabilitiesTests.Host();
        var started = await host.Answer(Process(22, "start", Text(1, "cmd"), Text(2, "/d"), Text(2, "/q"), Text(3, "OSPREY_PROBE"), Text(3, "probe-42"), Text(4, "shell")));
        Assert.True(started.Ok, started.Error);
        Assert.True(Docs.Number(Receipt(started), "pid") > 0);
        var written = await host.Answer(Write("shell", "echo heard-%OSPREY_PROBE%\r\n"));
        Assert.Equal(("echo heard-%OSPREY_PROBE%\r\n".Length, true), (Docs.Number(Receipt(written), "written"), written.Ok));
        var (_, heard, _) = await ReadUntil(host, "shell", (output, _) => output.Contains("heard-probe-42", StringComparison.Ordinal));
        Assert.False(heard);
        _ = await host.Answer(Write("shell", "exit 7\r\n"));
        var (_, exited, status) = await ReadUntil(host, "shell", (_, gone) => gone);
        Assert.Equal((true, 7L), (exited, status));
        var late = await host.Answer(Write("shell", "echo too late\r\n"));
        Assert.False(late.Ok);
        Assert.Contains("has exited", late.Error, StringComparison.Ordinal);
    }

    /// <summary>A stopped child ends; unknown or missing names fail by name.</summary>
    [Fact]
    public async Task AStoppedChildEndsAndUnknownOrMissingNamesFailByName()
    {
        Assert.SkipUnless(OperatingSystem.IsWindows(), "the child is cmd.exe");
        var host = CapabilitiesTests.Host();
        Assert.True((await host.Answer(Cmd("server"))).Ok);
        // A start under a name already running replaces that child, which is retired in the background.
        Assert.True((await host.Answer(Cmd("server"))).Ok);
        var stopped = await host.Answer(Process(25, "stop", Text(1, "server")));
        Assert.True(Docs.Flag(Receipt(stopped), "stopped"));
        var again = await host.Answer(Process(25, "stop", Text(1, "server")));
        Assert.False(Docs.Flag(Receipt(again), "stopped"));
        var unknown = await host.Answer(Process(24, "read", Text(1, "never"), Number(2, 10), Number(3, 0)));
        Assert.Equal((false, "No process named never"), (unknown.Ok, unknown.Error));
        foreach (var (command, name, refused) in new[] { ("osprey-no-such-command", "x", "Command not found: osprey-no-such-command"), (@"C:\no\such\tool.exe", "y", @"Command not found: C:\no\such\tool.exe") })
        {
            var absent = await host.Answer(Process(22, "start", Text(1, command), Text(4, name)));
            Assert.Equal((false, refused), (absent.Ok, absent.Error));
        }
    }

    /// <summary>A read never cuts a character unless the child has ended.</summary>
    [Fact]
    public void AReadNeverCutsACharacterUnlessTheChildHasEnded()
    {
        byte[] accented = [0x61, 0xC3, 0xA9], smile = [0xF0, 0x9F, 0x98, 0x80];
        Assert.Equal((1, 3, 1), (Child.Whole(accented, 2, false), Child.Whole(accented, 3, false), Child.Whole(accented, 2, true)));
        Assert.Equal((0, 4, 3), (Child.Whole(smile, 3, false), Child.Whole(smile, 9, false), Child.Whole(smile[..3], 3, true)));
        Assert.Equal(0, Child.Whole([], 8, false));
        if (OperatingSystem.IsWindows())
        {
            Assert.EndsWith("cmd.exe", Child.Resolve("cmd", Environment.SystemDirectory), StringComparison.OrdinalIgnoreCase);
            // MSYS2's usr\bin holds an extensionless bash script named cmd. Windows never runs a file
            // without an executable extension, so a lookup passes over it to the real cmd.exe.
            var msys = Directory.CreateTempSubdirectory("osprey-msys-");
            try
            {
                File.WriteAllText(Path.Combine(msys.FullName, "cmd"), "#!/usr/bin/env bash\n\"$COMSPEC\" \"$@\"\n");
                var path = msys.FullName + Path.PathSeparator + Environment.SystemDirectory;
                Assert.Equal(Path.Combine(Environment.SystemDirectory, "cmd.exe"), Child.Resolve("cmd", path), ignoreCase: true);
                _ = Assert.Throws<HostException>(() => Child.Resolve("cmd", msys.FullName));
            }
            finally
            {
                msys.Delete(true);
            }
        }
        else
        {
            Assert.EndsWith("sh", Child.Resolve("sh", Environment.GetEnvironmentVariable("PATH") ?? ""), StringComparison.Ordinal);
        }
    }
}
