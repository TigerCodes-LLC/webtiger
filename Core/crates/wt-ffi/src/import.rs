//! The reader of an imported file (085): a portable file's bytes (002 §6),
//! as what the app makes Spaces of. The file's JSON is read here and nowhere
//! else in the core's library; what a Space of it becomes is the app's rule.

use wt_app::{ImportFile, ImportIcon, ImportNode, ImportSpace, ImportTab};
use wt_import::{Icon, Node, Portable, PortableError};

/// What a portable file says, or the code it is refused with: no text, not
/// this format, or one written by a later WebTiger.
pub(crate) fn read(bytes: &[u8]) -> Result<ImportFile, &'static str> {
    let text = std::str::from_utf8(bytes).map_err(|_| PortableError::Malformed.code())?;
    let file = Portable::from_json(text).map_err(PortableError::code)?;
    Ok(ImportFile {
        source: file.source.app,
        spaces: file.spaces.into_iter().map(space).collect(),
        link_rules: file.link_rules.len(),
        tweaks: file.tweaks.len(),
        archived: file.archive.len(),
        notes: file
            .notes
            .into_iter()
            .map(|note| (note.code, note.count))
            .collect(),
    })
}

fn space(space: wt_import::Space) -> ImportSpace {
    ImportSpace {
        name: space.name,
        colour: space.colour,
        icon: match space.icon {
            None => ImportIcon::None,
            Some(Icon::Emoji(emoji)) => ImportIcon::Emoji(emoji),
            Some(Icon::Name(_) | Icon::Symbol(_)) => ImportIcon::Other,
        },
        logins: space.login_set,
        favourites: space.favourites.into_iter().map(node).collect(),
        sites: space.sites.into_iter().map(node).collect(),
        tabs: space
            .tabs
            .into_iter()
            .map(|tab| ImportTab {
                title: tab.title,
                address: tab.address,
                last_active_at: tab.last_active_at,
            })
            .collect(),
    }
}

/// A row of the file's tree. (A file's Groups are no deeper than its reader
/// lets JSON be.)
fn node(node: Node) -> ImportNode {
    match node {
        Node::Group { name, children } => ImportNode::Group {
            name,
            children: children.into_iter().map(self::node).collect(),
        },
        Node::Site { title, address, .. } => ImportNode::Site { title, address },
    }
}
