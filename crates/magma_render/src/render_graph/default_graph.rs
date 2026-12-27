use magma_app::World;

use crate::{render_graph::render_context::RenderContext, sync_windows::RenderWindow};

pub fn clear_pass(ctx: RenderContext, world: &World) {
    for (_, window) in world
        .component_store
        .get_components_ref::<RenderWindow>()
        .unwrap()
    {
        let view = window.texture_view.as_ref().unwrap();
        ctx.encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("Clear Pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: view,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color {
                        r: 0.0,
                        g: 0.0,
                        b: 1.0,
                        a: 1.0,
                    }),
                    store: wgpu::StoreOp::Store,
                },
                depth_slice: None,
            })],
            depth_stencil_attachment: None,
            occlusion_query_set: None,
            timestamp_writes: None,
            multiview_mask: None,
        });
    }
}
