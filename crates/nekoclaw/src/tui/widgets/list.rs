use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::Style,
    widgets::{Block, ListItem, ListState, StatefulWidget},
};

pub struct SelectList<'a> {
    block: Option<Block<'a>>,
    items: Vec<ListItem<'a>>,
    highlight_style: Style,
    highlight_symbol: &'a str,
}

impl<'a> SelectList<'a> {
    pub fn new<T: Into<ListItem<'a>>>(items: Vec<T>) -> Self {
        Self {
            block: None,
            items: items.into_iter().map(|i| i.into()).collect(),
            highlight_style: Style::default(),
            highlight_symbol: "> ",
        }
    }
    
    pub fn block(mut self, block: Block<'a>) -> Self {
        self.block = Some(block);
        self
    }
    
    pub fn highlight_style(mut self, style: Style) -> Self {
        self.highlight_style = style;
        self
    }
    
    pub fn highlight_symbol(mut self, symbol: &'a str) -> Self {
        self.highlight_symbol = symbol;
        self
    }
}

impl<'a> StatefulWidget for SelectList<'a> {
    type State = ListState;
    
    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        let list = ratatui::widgets::List::new(self.items)
            .highlight_style(self.highlight_style)
            .highlight_symbol(self.highlight_symbol);
        
        let list = if let Some(block) = self.block {
            list.block(block)
        } else {
            list
        };
        
        StatefulWidget::render(list, area, buf, state);
    }
}
