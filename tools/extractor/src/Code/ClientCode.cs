using System.Buffers.Binary;
using System.Globalization;
using System.Reflection;
using Cpp2IL.Core;
using Cpp2IL.Core.Model.Contexts;
using D3B.Extractor.Protocol;
using LibCpp2IL.Logging;

namespace D3B.Extractor.Code;

/// <summary>The installed client's IL2CPP code and metadata, opened with Cpp2IL, for the names its enums give and the protocol's types.</summary>
/// <remarks>
/// Cpp2IL keeps the client it opened in static state: a process holds one open at a time, so that another opening, such
/// as a test running beside, waits for this one to be disposed.
/// </remarks>
internal sealed class ClientCode : IDisposable
{
    private const uint MetadataMagic = 0xFAB11BAF;

    // The metadata version Cpp2IL was measured to read on 3.7.13.17: another one fails here, by its number.
    private const int MetadataVersion = 39;

    // The game connection's messages (verified, 3.7.13.17: 2,175 messages among 5,610 types); the connection phase's are
    // read by the relay by field path (docs/relay.md).
    private const string GameProtocol = "Ankama.Dofus.Protocol.Game";

    private static readonly SemaphoreSlim _gate = new(1, 1);

    private static bool _initialized;

    private readonly ApplicationAnalysisContext _application;
    private bool _disposed;

    private ClientCode(ApplicationAnalysisContext application)
    {
        _application = application;
    }

    /// <summary>Opens the client's code and metadata.</summary>
    /// <exception cref="InvalidDataException">The client lacks a file of its code, its metadata is not of the version measured, or Cpp2IL cannot read it.</exception>
    public static ClientCode Open(ClientInstall client)
    {
        var binary = Path.Combine(client.Root, "GameAssembly.dll");
        var metadata = Path.Combine(client.Root, "Dofus_Data", "il2cpp_data", "Metadata", "global-metadata.dat");
        var player = Path.Combine(client.Root, "UnityPlayer.dll");

        foreach (var file in new[] { binary, metadata, player })
        {
            if (!File.Exists(file))
            {
                throw new InvalidDataException($"The client has no {file}.");
            }
        }

        var version = MetadataVersionOf(metadata);

        if (version is not MetadataVersion)
        {
            throw new InvalidDataException($"The client's IL2CPP metadata is version {version}; the extractor reads version {MetadataVersion}.");
        }

        _gate.Wait();

        try
        {
            // Cpp2IL registers its plugins once a process: a second Init fails. It loads them from a folder it is given,
            // the current one by default: the tool names one of its own output, which holds none, so that no assembly
            // lying where the tool is run from is loaded.
            if (!_initialized)
            {
                LibLogger.Writer = new SilentLogWriter();
                Cpp2IlApi.Init(Path.Combine(AppContext.BaseDirectory, "cpp2il-plugins"));
                _initialized = true;
            }

            Cpp2IlApi.InitializeLibCpp2Il(binary, metadata, Cpp2IlApi.DetermineUnityVersion(player, Path.Combine(client.Root, "Dofus_Data")), false);

            var application = Cpp2IlApi.CurrentAppContext ?? throw new InvalidDataException("Cpp2IL opened the client but built no application.");

            return new ClientCode(application);
        }
        catch (Exception exception)
        {
            try
            {
                Cpp2IlApi.ResetInternalState();
            }
            finally
            {
                _gate.Release();
            }

            throw exception is InvalidDataException ? exception : new InvalidDataException($"Cpp2IL cannot read the client's code: {exception.Message}", exception);
        }
    }

    /// <summary>An enum's members and their values, as the bits they set.</summary>
    private static IEnumerable<(string Name, ulong Value)> Members(TypeAnalysisContext type)
    {
        return type.Fields
            .Where(field => field.IsStatic && field.Attributes.HasFlag(FieldAttributes.Literal))
            .Select(field => (field.Name, ValueOf(type.FullName, field.Name, field.ConstantValue)));
    }

    /// <summary>A member's value as the bits it sets, whatever the enum's underlying type, without sign extension.</summary>
    private static ulong ValueOf(string enumName, string member, object? value)
    {
        return value switch
        {
            sbyte number => (byte)number,
            byte number => number,
            short number => (ushort)number,
            ushort number => number,
            int number => (uint)number,
            uint number => number,
            long number => (ulong)number,
            ulong number => number,
            _ => throw new InvalidDataException($"{enumName}.{member} holds {value}, which is no integer."),
        };
    }

    private static TypeShape ShapeOf(TypeAnalysisContext type)
    {
        var literals = type.Fields
            .Where(field => field.IsStatic && field.Attributes.HasFlag(FieldAttributes.Literal))
            .Where(field => type.IsEnumType || field.FieldType.FullName == "System.Int32")
            .Select(field => (long)ValueOf(type.FullName, field.Name, field.ConstantValue))
            .ToList();
        var properties = type.Properties
            .Where(property => !property.IsStatic)
            .Select(property => new TypeShape.Property { Type = RefOf(property.PropertyType), HasSetter = property.Setter is not null })
            .ToList();

        return new TypeShape
        {
            Name = NameOf(type),
            IsEnum = type.IsEnumType,
            IsMessage = type.InterfaceContexts.Any(contract => contract.FullName == "Google.Protobuf.IBufferMessage"),
            Literals = type.IsEnumType ? literals.Select(value => (long)(int)value).ToList() : literals,
            Properties = properties,
        };
    }

    private static TypeRef RefOf(TypeAnalysisContext type)
    {
        if (type is GenericInstanceTypeAnalysisContext generic)
        {
            return new TypeRef { Name = NameOf(generic.GenericType), Arguments = [.. generic.GenericArguments.Select(RefOf)] };
        }

        return new TypeRef { Name = NameOf(type) };
    }

    // Cpp2IL names a nested type after its declaring ones with '+'; the schema writes protobuf's dots.
    private static string NameOf(TypeAnalysisContext type)
    {
        return type.FullName.Replace('+', '.');
    }

    private static int MetadataVersionOf(string path)
    {
        Span<byte> header = stackalloc byte[8];

        using (var stream = File.OpenRead(path))
        {
            stream.ReadExactly(header);
        }

        if (BinaryPrimitives.ReadUInt32LittleEndian(header) != MetadataMagic)
        {
            throw new InvalidDataException($"{path} is not IL2CPP metadata.");
        }

        return BinaryPrimitives.ReadInt32LittleEndian(header[4..]);
    }
    /// <summary>Reads the flags enum of a name, such as <c>MapInformationFlags</c>, wherever the client declares it.</summary>
    /// <exception cref="InvalidDataException">No type or several bear the name, or it is no enum.</exception>
    public FlagEnum FlagEnum(string name)
    {
        var type = EnumType(name);

        return Code.FlagEnum.From(type.FullName, Members(type));
    }

    /// <summary>Reads the enum of a name whose values are names, such as <c>ActionId</c>, wherever the client declares it.</summary>
    /// <exception cref="InvalidDataException">No type or several bear the name, it is no enum, or two members hold one value.</exception>
    public NamedEnum NamedEnum(string name)
    {
        var type = EnumType(name);

        // A value, unlike a bit, keeps its sign: a member -1 of an int enum is -1, not 4,294,967,295.
        var members = type.Fields
            .Where(field => field.IsStatic && field.Attributes.HasFlag(FieldAttributes.Literal))
            .Select(field => (field.Name, Convert.ToInt64(field.ConstantValue, CultureInfo.InvariantCulture)));

        return Code.NamedEnum.From(type.FullName, members);
    }

    /// <summary>The shapes of the game protocol's types, nested ones included, from the metadata alone.</summary>
    /// <exception cref="InvalidDataException">The client has no assembly of the game protocol, or several.</exception>
    public IReadOnlyList<TypeShape> ProtocolTypes()
    {
        var assemblies = _application.Assemblies.Where(assembly => assembly.Definition?.AssemblyName.Name == GameProtocol).ToList();

        if (assemblies.Count is not 1)
        {
            throw new InvalidDataException($"The client's code holds {assemblies.Count} assemblies named {GameProtocol}, where the extractor reads one.");
        }

        var shapes = new List<TypeShape>();
        var pending = new Stack<TypeAnalysisContext>(assemblies[0].Types.Where(type => type.DeclaringType is null));

        while (pending.TryPop(out var type))
        {
            foreach (var nested in type.NestedTypes)
            {
                pending.Push(nested);
            }

            shapes.Add(ShapeOf(type));
        }

        return shapes;
    }

    public void Dispose()
    {
        if (_disposed)
        {
            return;
        }

        _disposed = true;

        try
        {
            Cpp2IlApi.ResetInternalState();
        }
        finally
        {
            _gate.Release();
        }
    }

    /// <summary>The one enum of a name, wherever the client declares it.</summary>
    /// <exception cref="InvalidDataException">No type or several bear the name, or it is no enum.</exception>
    private TypeAnalysisContext EnumType(string name)
    {
        var types = _application.Assemblies.SelectMany(assembly => assembly.Types).Where(type => type.Name == name).ToList();

        if (types.Count is not 1)
        {
            throw new InvalidDataException($"The client's code declares {types.Count} types named {name}, where the extractor reads one.");
        }

        return types[0].IsEnumType ? types[0] : throw new InvalidDataException($"{types[0].FullName} is no enum.");
    }
}
