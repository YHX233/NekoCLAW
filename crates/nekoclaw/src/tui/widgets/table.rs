use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::Style,
    widgets::{Block, Row, TableState, StatefulWidget},
};

pub struct SelectTable<'a> {
    block: Option<Block<'a>>,
    rows: Vec<Row<'a>>,
    header: Option<Row<'a>>,
    widths: Vec<ratatui::layout::Constraint>,
    highlight_style: Style,
    highlight_symbol: &'a str,
}

impl<'a> SelectTable<'a> {
    pub fn new(rows: Vec<Row<'a>>) -> Self {
        Self {
            block: None,
            rows,
            header: None,
            widths: vec![],
            highlight_style: Style::default(),
            highlight_symbol: "> ",
        }
    }
    
    pub fn block(mut self, block: Block<'a>) -> Self {
        self.block = Some(block);
        self
    }
    
    pub fn header(mut self, header: Row<'a>) -> Self {
        self.header = Some(header);
        self
    }
    
    pub fn widths(mut self, widths: Vec<ratatui::layout::Constraint>) -> Self {
        self.widths = widths;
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

impl<'a> StatefulWidget for SelectTable<'a> {
    type State = TableState;
    
    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        let mut table = ratatui::widgets::Table::new(self.rows, &self.widths)
            .row_highlight_style(self.highlight_style)
            .highlight_symbol(self.highlight_symbol);
        
        if let Some(header) = self.header {
            table = table.header(header);
        }
        
        let table = if let Some(block) = self.block {
            table.block(block)
        } else {
            table
        };
        
        StatefulWidget::render(table, area, buf, state);
    }
}
