using Avalonia;
using Avalonia.Controls;
using Avalonia.Headless;
using Avalonia.Threading;
using Avalonia.VisualTree;
using D3B.App.ViewModels;
using D3B.App.ViewModels.Settings;
using D3B.App.Views;

namespace D3B.App.Tests.Views;

public sealed class RoutePickerViewTests
{
    private static Task<T> OnTheUIThreadAsync<T>(Func<T> action)
    {
        return HeadlessUnitTestSession.GetOrStartForAssembly(typeof(RoutePickerViewTests).Assembly).Dispatch(action, TestContext.Current.CancellationToken);
    }

    [Fact]
    public async Task ALongListOfCharactersScrollsAndKeepsItsButtonsInTheWindow()
    {
        var (scrolls, buttonsInside) = await OnTheUIThreadAsync(() =>
        {
            var choices = Enumerable.Range(1, 30).Select(index => ($"c{index}", $"Character {index}", $"Level {index} · account{index}", false));
            var picker = new RoutePickerViewModel(new Dialogs(), "Choose a character", "None", "Clear", "Cancel", choices, true, _ => { });
            var window = new Window { Content = new RoutePickerView { DataContext = picker }, Width = 600, Height = 768 };

            window.Show();
            Dispatcher.UIThread.RunJobs();

            var viewer = window.GetVisualDescendants().OfType<ScrollViewer>().SingleOrDefault();
            var buttons = window.GetVisualDescendants().OfType<Button>().Where(button => button.Content is "Cancel" or "Clear").ToList();
            var inside = buttons.Count == 2 && buttons.All(button => button.TranslatePoint(new Point(0, button.Bounds.Height), window) is { } bottom && bottom.Y <= window.Bounds.Height);

            window.Close();

            return (viewer is not null && viewer.Extent.Height > viewer.Viewport.Height, inside);
        });

        Assert.True(scrolls);
        Assert.True(buttonsInside);
    }
}
