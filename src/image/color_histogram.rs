use super::ImageCollection;

pub struct ColorHistogram {
    pub histogram: [u32; 256],
    pub colors: Vec<u8>,
    buffer: Vec<(u8, u32)>,
}

impl ColorHistogram {
    pub fn new() -> Self {
        ColorHistogram {
            histogram: [0; 256],
            colors: Vec::new(),
            buffer: Vec::new(),
        }
    }

    pub fn clear(&mut self) {
        self.histogram.fill(0);
    }

    pub fn add_image(&mut self, image: &impl ImageCollection) {
        for color in image.data().iter() {
            let color = *color as usize;
            self.histogram[color] = self.histogram[color].saturating_add(1);
        }
    }

    pub fn add_image_item(&mut self, image: &impl ImageCollection, item: u32) {
        for color in image.item_data(item).iter() {
            let color = *color as usize;
            self.histogram[color] = self.histogram[color].saturating_add(1);
        }
    }

    pub fn get_colors(&mut self) -> &[u8] {
        self.buffer.splice(.., self.histogram.iter().enumerate().filter_map(|(c, &n)| {
            if n != 0 {
                Some(((c & 0xff) as u8, n))
            } else {
                None
            }
        }));
        self.buffer.sort_by_key(|&(_, n)| -(n as i64));
        self.colors.splice(.., self.buffer.iter().map(|&(c, _)| c));
        &self.colors
    }
}
