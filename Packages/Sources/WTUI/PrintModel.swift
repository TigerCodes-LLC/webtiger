// Printing a page, and saving it as a PDF (105), the window's part: what the menu's items and
// the command bar ask. Whether the page may be printed now is the core's word
// (`WindowSnapshot.printable`); which page, by what name, and how, are the core's and the
// engine's. The commands are for the page the window shows: a Preview's while there is one, as
// zoom and Find are (100 D9), and a Quick window's one page.
import WTContract

extension BrowserModel {
    /// Print… and Save as PDF have something to do: the core says the page the window shows may
    /// be printed now. Wherever the core would refuse them they cannot be chosen, so a refusal
    /// is no more than a moment's difference, and nothing is said of it here: a PDF the core
    /// could not begin is in Downloads as failed, with its reason.
    var canPrint: Bool {
        printable && pageShownTabID != nil
    }

    /// Prints the page the window shows: the core asks the engine for the system's panel, over
    /// the window.
    func printThePage() {
        guard canPrint, let shown = pageShownTabID else { return }
        var print = WTPrintPage()
        print.tabID = shown
        send(.printPage(print))
    }

    /// Saves the page the window shows as a PDF (105 §3.3): a download, named here, as every
    /// download is the shell's to name, and listed in Downloads with the others.
    func saveThePageAsPDF() {
        guard canPrint, let shown = pageShownTabID else { return }
        var save = WTSavePageAsPdf()
        save.tabID = shown
        save.downloadID = session.engine.newDownloadID()
        send(.savePageAsPdf(save))
    }
}
