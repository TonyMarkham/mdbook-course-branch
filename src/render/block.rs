/// One block of a file: its style, title, and what is inside.
pub(crate) struct Block {
    pub(crate) style: &'static str,
    pub(crate) title: &'static str,
    pub(crate) body: String,
}
