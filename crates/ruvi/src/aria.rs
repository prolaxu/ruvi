//! What elements are to a screen reader: `role` and `aria-*`.

/// `role="..."`: what kind of thing an element is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Button,
    Link,
    Checkbox,
    Switch,
    Radio,
    RadioGroup,
    Tab,
    TabList,
    TabPanel,
    Menu,
    MenuItem,
    Combobox,
    Listbox,
    Option,
    Slider,
    Progressbar,
    Dialog,
    AlertDialog,
    Alert,
    Status,
    Tooltip,
    Heading,
    Img,
    List,
    ListItem,
    Tree,
    TreeItem,
    Table,
    Row,
    Cell,
    ColumnHeader,
    Group,
    Toolbar,
    Navigation,
    Search,
    Form,
}

/// What an element's `role` and `aria-*` say now. `None`: not given.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Aria {
    pub role: Option<Role>,
    /// `aria-label`: its name, instead of the text in it.
    pub label: Option<String>,
    pub checked: Option<bool>,
    pub selected: Option<bool>,
    pub expanded: Option<bool>,
    /// It and all in it are only there for their looks.
    pub hidden: Option<bool>,
    /// `aria-valuenow`, `aria-valuemin` and `aria-valuemax`.
    pub value: Option<f32>,
    pub min: Option<f32>,
    pub max: Option<f32>,
    /// `aria-description`: more about it, read after its name.
    pub description: Option<String>,
    /// `aria-invalid`: what is entered in it is wrong.
    pub invalid: Option<bool>,
    /// `aria-readonly`, or a text box that is `readonly`.
    pub readonly: Option<bool>,
}

/// A box with a `role` or `aria-*`, and its subtree.
#[derive(Debug)]
pub struct AriaMeta {
    pub index: usize,
    pub boxes: (usize, usize),
    pub texts: (usize, usize),
    /// The list it is in the first row of: every row has a copy.
    pub list: Option<usize>,
}
