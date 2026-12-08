using D3B.Protocol.Game;
using Google.Protobuf;

namespace D3B.Protocol.Tests.Game;

public sealed class FightTackleTests
{
    // A tackle as client 3.8.2.5's server sends it, measured on report D3B-2VMS-TY's capture (D613): its 10 tackles carry
    // their list on field 2, none on field 1. Built from the numbers, so that a wrong number in the .proto fails here.
    [Fact]
    public void TheTacklersAreReadFromTheListClient3825sServerFills()
    {
        using var stream = new MemoryStream();

        using (var output = new CodedOutputStream(stream, leaveOpen: true))
        {
            output.WriteTag(2, WireFormat.WireType.LengthDelimited);
            output.WriteLength(CodedOutputStream.ComputeInt64Size(-3) + CodedOutputStream.ComputeInt64Size(-4));
            output.WriteInt64(-3);
            output.WriteInt64(-4);
        }

        Assert.Equal([-3L, -4L], FightTackle.Parser.ParseFrom(stream.ToArray()).TacklerIds);
    }
}
