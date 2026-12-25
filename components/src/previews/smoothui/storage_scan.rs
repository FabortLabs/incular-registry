use crate::ui::smoothui::storage_scan::{StorageItem, StorageScan};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || {
            Signal::new(vec![
                StorageItem::new("Photos", 148.0, Color::rgba(59, 130, 246, 255)),
                StorageItem::new("Apps", 92.5, Color::rgba(16, 185, 129, 255)),
                StorageItem::new("System", 41.0, Color::rgba(139, 92, 246, 255)),
                StorageItem::new("Downloads", 36.2, Color::rgba(245, 158, 11, 255)).clearable(),
                StorageItem::new("Bin", 18.4, Color::rgba(236, 72, 153, 255)).clearable(),
            ])
        },
        |items, _| {
            let clear = items.clone();
            StorageScan::new("This computer", 512.0, items.get(), move |index| {
                clear.update(|items| {
                    items.remove(index);
                });
            })
            .into()
        },
    )
}
