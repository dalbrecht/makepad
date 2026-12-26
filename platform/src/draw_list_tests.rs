    use super::*;
    use crate::texture::CxTexturePool;

    #[test]
    fn texture_slot_batching_comparison_is_symmetric() {
        let mut textures = CxTexturePool::default();
        let none: Option<Texture> = None;
        let texture_t = Some(textures.alloc(TextureFormat::Unknown));
        let texture_u = Some(textures.alloc(TextureFormat::Unknown));
        let merges =
            |existing: &Option<Texture>, new: &Option<Texture>| !texture_slots_neq(existing, new);

        assert!(merges(&none, &none));
        assert!(merges(&texture_t, &texture_t));
        assert!(!merges(&none, &texture_t));
        assert!(!merges(&texture_t, &none));
        assert!(!merges(&texture_t, &texture_u));
    }

    #[test]
    fn draw_item_id_at_order_index_returns_none_for_stale_indices() {
        let mut draw_list = CxDrawList::default();

        // Simulate Frame N: push 5 items
        for _ in 0..5 {
            draw_list.draw_items.push_item(1, CxDrawKind::Empty);
        }
        assert_eq!(draw_list.draw_items.len(), 5);
        assert_eq!(draw_list.draw_item_order_len(), 5);

        // Simulate Frame N+1: clear and push only 2 items.
        // recording_gen and uniforms_gen must be non-zero.
        draw_list.clear_draw_items(2, 1, 1);
        assert_eq!(draw_list.draw_items.len(), 0);
        for _ in 0..2 {
            draw_list.draw_items.push_item(2, CxDrawKind::Empty);
        }
        assert_eq!(draw_list.draw_items.len(), 2);

        // Accessing index 0 and 1 should work
        assert!(draw_list.draw_item_id_at_order_index(0).is_some());
        assert!(draw_list.draw_item_id_at_order_index(1).is_some());

        // Accessing index 2+ should return None (beyond current used count)
        assert_eq!(draw_list.draw_item_id_at_order_index(2), None);
        assert_eq!(draw_list.draw_item_id_at_order_index(4), None);

        // Buffer still has capacity from Frame N
        assert!(draw_list.draw_items.buffer.len() >= 5);
    }

    #[test]
    fn clear_draw_items_resets_used_count() {
        let mut draw_list = CxDrawList::default();
        draw_list.draw_items.push_item(1, CxDrawKind::Empty);
        draw_list.draw_items.push_item(1, CxDrawKind::Empty);
        assert_eq!(draw_list.draw_items.len(), 2);

        draw_list.clear_draw_items(2, 1, 1);
        assert_eq!(draw_list.draw_items.len(), 0);
        assert_eq!(draw_list.draw_item_order_len(), 0);

        // Buffer preserved for reuse
        assert_eq!(draw_list.draw_items.buffer.len(), 2);
    }
