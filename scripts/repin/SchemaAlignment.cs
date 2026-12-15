using System.Text;
using D3B.Protocol.Mapping;
using Google.Protobuf.Reflection;

namespace D3B.Scripts.Repin;

/// <summary>Aligns an old build's obfuscated schema with a new build's, so an old type's name can be carried to the new.</summary>
/// <remarks>
/// <para>
/// A build changing its schema renames every type but keeps each field's number (D607): the two schemas are the same
/// shape under two namings. The obfuscator also keeps the declaration order, so the old type at index <c>i</c> of a file
/// is the new type at index <c>i</c>. <see cref="Align"/> pairs by that order and checks a structural colour refinement
/// agrees, both to catch a build that reordered or reshaped its schema and to be sure the order is the structure's.
/// </para>
/// <para>
/// Nodes are every message and enum of both schemas, nested ones and map entries included. The refinement labels each
/// node by its fields (number, kind, repeated, oneof) and, round by round, by the colours of the types its fields name
/// and of the types whose fields name it: incoming references tell apart empty messages the obfuscation carries by an Any.
/// </para>
/// </remarks>
internal sealed class SchemaAlignment
{
    private const int MaxRounds = 50;

    private readonly List<Node> _nodes = [];
    private readonly Dictionary<(int Side, string FullName), Node> _byName = [];

    public SchemaAlignment(ProtocolSchema old, ProtocolSchema @new)
    {
        ArgumentNullException.ThrowIfNull(old);
        ArgumentNullException.ThrowIfNull(@new);

        Add(0, old);
        Add(1, @new);
        Link();
    }

    /// <summary>Gets the number of nodes of the old schema.</summary>
    public int OldCount => _nodes.Count(node => node.Side is 0);

    /// <summary>Gets the number of nodes of the new schema.</summary>
    public int NewCount => _nodes.Count(node => node.Side is 1);

    /// <summary>Gets the number of refinement rounds the last <see cref="Align"/> took.</summary>
    public int Rounds { get; private set; }

    /// <summary>Gets how many nodes the structural refinement paired on its own in the last <see cref="Align"/>.</summary>
    public int StructuralCount { get; private set; }

    /// <summary>Pairs every old node with a new one by declaration order, checked against the structural refinement.</summary>
    /// <param name="problems">What contradicts the order: a file whose node sets differ, or a structural pair that disagrees.</param>
    /// <returns>The map from each old type's full name to the new type's.</returns>
    public IReadOnlyDictionary<string, string> Align(out IReadOnlyList<string> problems)
    {
        var structural = Refine();
        var found = new List<string>();
        var oldOrder = OrderByFile(0);
        var newOrder = OrderByFile(1);
        var map = new Dictionary<string, string>(StringComparer.Ordinal);

        foreach (var file in oldOrder.Keys.Union(newOrder.Keys, StringComparer.Ordinal).Order(StringComparer.Ordinal))
        {
            if (!oldOrder.TryGetValue(file, out var olds) || !newOrder.TryGetValue(file, out var news))
            {
                found.Add($"{file} is in only one of the two schemas.");

                continue;
            }

            if (olds.Count != news.Count)
            {
                found.Add($"{file}: {olds.Count} nodes old, {news.Count} new.");

                continue;
            }

            for (var i = 0; i < olds.Count; i++)
            {
                map[olds[i].FullName] = news[i].FullName;

                if (structural.TryGetValue(olds[i], out var paired) && paired != news[i])
                    found.Add($"{file}[{i}]: structure pairs {olds[i].FullName} with {paired.FullName}, order with {news[i].FullName}.");
            }
        }

        problems = found;

        return map;
    }

    private void Add(int side, ProtocolSchema schema)
    {
        foreach (var file in schema.Files)
        {
            foreach (var message in Messages(file.MessageTypes))
                AddNode(side, Node.OfMessage(side, file.Name, message));

            foreach (var type in EnumsOf(file))
                AddNode(side, Node.OfEnum(side, file.Name, type));
        }
    }

    private void AddNode(int side, Node node)
    {
        // A name added once stands for its node; the schema does not repeat a full name within a side.
        if (_byName.TryAdd((side, node.FullName), node))
            _nodes.Add(node);
    }

    // Resolves each message field's named type to a node, and records the reverse edge for the refinement.
    private void Link()
    {
        foreach (var node in _nodes)
        {
            if (node.Message is not { } message)
                continue;

            foreach (var field in message.Fields.InDeclarationOrder())
            {
                if (field.FieldType is not (FieldType.Message or FieldType.Group or FieldType.Enum))
                    continue;

                var target = field.FieldType is FieldType.Enum ? field.EnumType.FullName : field.MessageType.FullName;

                if (_byName.TryGetValue((node.Side, target), out var resolved))
                {
                    node.Out.Add((field.FieldNumber, resolved));
                    resolved.In.Add((field.FieldNumber, node));
                }
            }
        }
    }

    // Refines a colour per node until the partition is stable, then pairs a colour's lone old node with its lone new one.
    private Dictionary<Node, Node> Refine()
    {
        var colours = new Dictionary<string, int>(StringComparer.Ordinal);

        foreach (var node in _nodes)
            node.Colour = Intern(colours, node.Label);

        var builder = new StringBuilder();

        for (var round = 0; round < MaxRounds; round++)
        {
            var next = new int[_nodes.Count];

            for (var i = 0; i < _nodes.Count; i++)
            {
                var node = _nodes[i];

                builder.Clear();
                builder.Append(node.Colour).Append("|out:");

                foreach (var (number, target) in node.Out.OrderBy(edge => edge.Number).ThenBy(edge => edge.Target.Colour))
                    builder.Append(number).Append(':').Append(target.Colour).Append(';');

                builder.Append("|in:");

                foreach (var (number, source) in node.In.OrderBy(edge => edge.Number).ThenBy(edge => edge.Source.Colour))
                    builder.Append(number).Append(':').Append(source.Colour).Append(';');

                next[i] = Intern(colours, builder.ToString());
            }

            var before = _nodes.Select(node => node.Colour).Distinct().Count();

            for (var i = 0; i < _nodes.Count; i++)
                _nodes[i].Colour = next[i];

            Rounds = round + 1;

            if (_nodes.Select(node => node.Colour).Distinct().Count() == before)
                break;
        }

        var pairs = new Dictionary<Node, Node>();

        foreach (var group in _nodes.GroupBy(node => node.Colour))
        {
            var olds = group.Where(node => node.Side is 0).ToList();
            var news = group.Where(node => node.Side is 1).ToList();

            if (olds.Count is 1 && news.Count is 1)
                pairs[olds[0]] = news[0];
        }

        StructuralCount = pairs.Count;

        return pairs;
    }

    // The nodes of a file on one side, in the order they were added, which is the schema's declaration order.
    private Dictionary<string, List<Node>> OrderByFile(int side)
    {
        var result = new Dictionary<string, List<Node>>(StringComparer.Ordinal);

        foreach (var node in _nodes)
        {
            if (node.Side != side)
                continue;

            (result.TryGetValue(node.File, out var list) ? list : result[node.File] = []).Add(node);
        }

        return result;
    }

    private static IEnumerable<MessageDescriptor> Messages(IEnumerable<MessageDescriptor> messages)
    {
        foreach (var message in messages)
        {
            yield return message;

            foreach (var nested in Messages(message.NestedTypes))
                yield return nested;
        }
    }

    private static IEnumerable<EnumDescriptor> EnumsOf(FileDescriptor file)
    {
        return file.EnumTypes.Concat(Messages(file.MessageTypes).SelectMany(message => message.EnumTypes));
    }

    private static int Intern(Dictionary<string, int> table, string key)
    {
        if (!table.TryGetValue(key, out var id))
            table[key] = id = table.Count;

        return id;
    }

    /// <summary>A message or enum of one schema, with the edges to and from the message types its fields name.</summary>
    private sealed class Node
    {
        public int Side { get; private init; }

        public string FullName { get; private init; } = string.Empty;

        public string File { get; private init; } = string.Empty;

        public string Label { get; private init; } = string.Empty;

        public MessageDescriptor? Message { get; private init; }

        public int Colour { get; set; }

        public List<(int Number, Node Target)> Out { get; } = [];

        public List<(int Number, Node Source)> In { get; } = [];

        public static Node OfMessage(int side, string file, MessageDescriptor message)
        {
            var builder = new StringBuilder();

            builder.Append("M|").Append(file).Append('|').Append(message.ToProto().Options?.MapEntry is true).Append('|');

            foreach (var field in message.Fields.InDeclarationOrder().OrderBy(field => field.FieldNumber))
            {
                var kind = field.FieldType switch
                {
                    FieldType.Message or FieldType.Group => "msg",
                    FieldType.Enum => "enum",
                    _ => field.FieldType.ToString(),
                };

                // A oneof is named by the numbers of its fields, which the rename keeps, not by its obfuscated name.
                var oneof = field.RealContainingOneof is { } group ? string.Join(",", group.Fields.Select(member => member.FieldNumber).Order()) : "-";

                builder.Append(field.FieldNumber).Append(':').Append(kind).Append(':').Append(field.IsRepeated).Append(':').Append(oneof).Append(';');
            }

            return new Node { Side = side, FullName = message.FullName, File = file, Label = builder.ToString(), Message = message };
        }

        public static Node OfEnum(int side, string file, EnumDescriptor type)
        {
            var values = string.Join(",", type.Values.Select(value => value.Number).Order());

            return new Node { Side = side, FullName = type.FullName, File = file, Label = $"E|{file}|{values}" };
        }
    }
}
