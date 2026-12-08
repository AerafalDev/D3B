using Avalonia.Media;
using D3B.App.ViewModels.Characters;

namespace D3B.App.Tests.ViewModels.Characters;

public sealed class BreedColorsTests
{
    private static readonly Color _neutral = Color.Parse("#4A4B55");

    [Fact]
    public void TheBellaphoneOfClient38HasAColourOfItsOwn()
    {
        Assert.NotEqual(_neutral, ColorOf(21));
        Assert.NotEqual(ColorOf(20), ColorOf(21));
    }

    [Fact]
    public void ABreedTheClientDoesNotHaveTakesTheNeutralGrey()
    {
        Assert.Equal(_neutral, ColorOf(null));
        Assert.Equal(_neutral, ColorOf(19));
        Assert.Equal(_neutral, ColorOf(22));
    }

    private static Color ColorOf(int? breedId)
    {
        return Assert.IsAssignableFrom<ISolidColorBrush>(BreedColors.Of(breedId)).Color;
    }
}
