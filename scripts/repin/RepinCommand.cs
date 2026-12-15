using System.CommandLine;
using D3B.Data;
using D3B.Data.Packs;
using D3B.Protocol.Mapping;
using D3B.Scripts.Unity;
using Google.Protobuf;

namespace D3B.Scripts.Repin;

/// <summary>The command that carries a build's pins onto the next build when the obfuscation only renamed its types.</summary>
internal static class RepinCommand
{
    private const int Written = 0;
    private const int DoesNotHold = 1;
    private const int Missing = 2;

    public static RootCommand Create()
    {
        var client = new Option<DirectoryInfo?>("--client")
        {
            Description = @"The new client whose build to re-pin. Defaults to where Ankama's launcher installed it on Windows, else %LOCALAPPDATA%\Ankama\Dofus-dofus3.",
        };
        var version = new Option<string?>("--client-version")
        {
            Description = "The new client version to re-pin, instead of the installed client's.",
        };
        var from = new Option<string?>("--from")
        {
            Description = "The previous build whose pins to carry, such as 3.8.4.8. Defaults to the newest pins file older than the new build.",
        };
        var data = new Option<DirectoryInfo?>("--data")
        {
            Description = @"The directory schemas are kept in, one directory per client version. Defaults to %LOCALAPPDATA%\D3B\data.",
        };
        var pins = new Option<DirectoryInfo?>("--pins")
        {
            Description = "The directory of pinned pairs, one <client version>.json per build. Defaults to src/D3B.Protocol/Pins.",
        };
        var command = new RootCommand("Carries a Dofus 3 build's pins onto the next build when the obfuscation only renamed its types (D607).")
        {
            client,
            version,
            from,
            data,
            pins,
        };

        command.SetAction(result => Run(
            result.GetValue(client),
            result.GetValue(version),
            result.GetValue(from),
            result.GetValue(data)?.FullName ?? PackLocations.DefaultRoot,
            result.GetValue(pins)?.FullName ?? DefaultPins()));

        return command;
    }

    private static string DefaultPins()
    {
        var scripts = AppContext.GetData("EntryPointFileDirectoryPath") as string ?? Path.Combine(Directory.GetCurrentDirectory(), "scripts");

        return Path.GetFullPath(Path.Combine(scripts, "..", "src", "D3B.Protocol", "Pins"));
    }

    private static int Run(DirectoryInfo? clientDirectory, string? version, string? from, string root, string pinsDirectory)
    {
        string toVersion;

        try
        {
            toVersion = version ?? ClientBuild.Read(ClientInstall.Locate(clientDirectory).Root).Version;
        }
        catch (Exception exception) when (exception is IOException or InvalidDataException or ArgumentException)
        {
            Console.Error.WriteLine(exception.Message);

            return Missing;
        }

        if (!Directory.Exists(pinsDirectory))
        {
            Console.Error.WriteLine($"No directory of pins in {pinsDirectory}: name it with --pins.");

            return Missing;
        }

        var fromVersion = from ?? PreviousPins(pinsDirectory, toVersion);

        if (fromVersion is null)
        {
            Console.Error.WriteLine($"No pins older than {toVersion} in {pinsDirectory}: name the previous build with --from.");

            return Missing;
        }

        try
        {
            return Carry(root, pinsDirectory, fromVersion, toVersion);
        }
        catch (Exception exception) when (exception is IOException or UnauthorizedAccessException or InvalidDataException or InvalidProtocolBufferException or ArgumentException)
        {
            Console.Error.WriteLine($"The pins could not be carried: {exception.Message}");

            return DoesNotHold;
        }
    }

    private static int Carry(string root, string pinsDirectory, string fromVersion, string toVersion)
    {
        var oldSchemaPath = SchemaFile.PathOf(root, fromVersion);
        var newSchemaPath = SchemaFile.PathOf(root, toVersion);

        foreach (var (what, path) in ((string, string)[])[($"schema of {fromVersion}", oldSchemaPath), ($"schema of {toVersion}", newSchemaPath)])
        {
            if (!File.Exists(path))
            {
                Console.Error.WriteLine($"No {what} in {path}: write it with dotnet run --file scripts/schema.cs.");

                return Missing;
            }
        }

        var fromPinsPath = PinnedPairsFile.PathOf(pinsDirectory, fromVersion);

        if (!File.Exists(fromPinsPath))
        {
            Console.Error.WriteLine($"No pins of {fromVersion} in {fromPinsPath}.");

            return Missing;
        }

        var oldSchema = ProtocolSchema.Load(oldSchemaPath);
        var newSchema = ProtocolSchema.Load(newSchemaPath);
        var pins = PinnedPairsFile.Read(fromPinsPath, fromVersion);
        var alignment = new SchemaAlignment(oldSchema, newSchema);
        var map = alignment.Align(out var problems);

        Console.WriteLine($"Schemas: {alignment.OldCount} nodes of {fromVersion}, {alignment.NewCount} of {toVersion}; paired by structure {alignment.StructuralCount} in {alignment.Rounds} rounds, by declaration order {map.Count}");

        if (problems.Count > 0)
        {
            Console.Error.WriteLine($"The alignment does not hold: {problems.Count} problems. The build may have reordered or reshaped its schema; re-pin it from its captures and code (D607).");

            foreach (var line in problems.Take(20))
                Console.Error.WriteLine($"  problem: {line}");

            return DoesNotHold;
        }

        var missing = new List<string>();

        pins.ClientVersion = toVersion;

        foreach (var pin in pins.Messages)
        {
            if (map.TryGetValue(pin.Obfuscated, out var renamed))
                pin.Obfuscated = renamed;
            else
                missing.Add($"{pin.Readable} -> {pin.Obfuscated} (message)");
        }

        foreach (var pin in pins.Enums)
        {
            if (map.TryGetValue(pin.Obfuscated, out var renamed))
                pin.Obfuscated = renamed;
            else
                missing.Add($"{pin.Readable} -> {pin.Obfuscated} (enum)");
        }

        if (missing.Count > 0)
        {
            Console.Error.WriteLine($"{missing.Count} pins name a type the alignment did not carry; the schema changed more than its names.");

            foreach (var line in missing.Take(20))
                Console.Error.WriteLine($"  unaligned: {line}");

            return DoesNotHold;
        }

        var outPath = PinnedPairsFile.PathOf(pinsDirectory, toVersion);
        var json = new JsonFormatter(JsonFormatter.Settings.Default.WithIndentation()).Format(pins);

        // The pins file is committed with LF line endings (.gitattributes), so write LF whatever the platform.
        File.WriteAllText(outPath, json + "\n");

        Console.WriteLine($"Carried {pins.Messages.Count} message pins and {pins.Enums.Count} enum pins from {fromVersion} to {toVersion}");
        Console.WriteLine($"Pins: {outPath}. Map the build to check it holds: dotnet run --file scripts/mapping.cs.");

        return Written;
    }

    /// <summary>The newest build with a pins file whose version sorts before the new build's, by the client's four numbers.</summary>
    private static string? PreviousPins(string pinsDirectory, string toVersion)
    {
        return Directory.EnumerateFiles(pinsDirectory, "*.json")
            .Select(path => Path.GetFileNameWithoutExtension(path))
            .Where(name => Compare(name, toVersion) < 0)
            .OrderByDescending(name => name, Comparer<string>.Create(Compare))
            .FirstOrDefault();
    }

    private static int Compare(string left, string right)
    {
        static int[] Parts(string version)
        {
            return version.Split('.').Select(part => int.TryParse(part, out var number) ? number : -1).ToArray();
        }

        var a = Parts(left);
        var b = Parts(right);

        for (var i = 0; i < Math.Max(a.Length, b.Length); i++)
        {
            var difference = (i < a.Length ? a[i] : 0) - (i < b.Length ? b[i] : 0);

            if (difference != 0)
                return Math.Sign(difference);
        }

        return 0;
    }
}
