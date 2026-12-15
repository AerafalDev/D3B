#!/usr/bin/env dotnet
#:package Google.Protobuf
#:package System.CommandLine
#:project ../src/D3B.Data/D3B.Data.csproj
#:project ../src/D3B.Protocol/D3B.Protocol.csproj
#:include repin/RepinCommand.cs
#:include repin/SchemaAlignment.cs
#:include unity/ClientInstall.cs

using System.Globalization;
using D3B.Scripts.Repin;

// Carries a build's pinned pairs onto the next build when the obfuscation only renamed its types (D607): the schemas
// keep each field's number and the declaration order, so the old type at index i of a file is the new type at index i.
// It aligns the two builds' schemas by that order, checks a structural refinement agrees, then writes the new build's
// pins file by renaming each pin's obfuscated name; map the build afterwards to confirm the mapping holds.
// Usage: dotnet run --file scripts/repin.cs -- [--client <dir> | --client-version <version>] [--from <version>]
// [--data <dir>] [--pins <dir>]; --help describes the options.
// Only the pins file, which is ours, is written; never a pack, schema, mapping or capture. When the alignment does not
// hold, the schema changed more than its names, and the build is re-pinned from its captures and code instead.
// Exit code: 0 when the pins are written; 1 when the alignment does not hold; 2 when a schema or the previous pins are missing.

CultureInfo.DefaultThreadCurrentCulture = CultureInfo.InvariantCulture;
CultureInfo.CurrentCulture = CultureInfo.InvariantCulture;

return RepinCommand.Create().Parse(args).Invoke();
