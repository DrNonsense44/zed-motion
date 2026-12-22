use super::*;
use std::sync::Mutex;
static SETTINGS: Mutex<[f32; 8]> = Mutex::new([0.; 8]);
static FAILED: AtomicBool = AtomicBool::new(false);
pub fn set_motion_effects(options: [f32; 8]) {
    *SETTINGS.lock().unwrap() = options;
}
// Keep the event transform identical to the composite shader's output-to-source map.
pub fn motion_pointer(
    mut p: gpui::Point<gpui::Pixels>,
    size: gpui::Size<gpui::Pixels>,
) -> gpui::Point<gpui::Pixels> {
    let k = SETTINGS.lock().unwrap()[7];
    if k == 0.
        || FAILED.load(Ordering::Relaxed)
        || size.width <= gpui::px(0.)
        || size.height <= gpui::px(0.)
    {
        return p;
    }
    let x = p.x / size.width * 2. - 1.;
    let y = p.y / size.height * 2. - 1.;
    if x.abs() <= 1. && y.abs() <= 1. {
        p.x = size.width * (0.5 + 0.5 * x * (1. + k * y * y));
        p.y = size.height * (0.5 + 0.5 * y * (1. + k * x * x));
    }
    p
}
pub(super) fn disable() {
    FAILED.store(true, Ordering::Relaxed);
}
struct Surface {
    tex: ID3D11Texture2D,
    view: Option<ID3D11ShaderResourceView>,
    target: Option<ID3D11RenderTargetView>,
}
impl Surface {
    fn new(d: &ID3D11Device, mut desc: D3D11_TEXTURE2D_DESC, small: bool) -> Result<Self> {
        desc.MiscFlags = 0;
        desc.BindFlags = D3D11_BIND_SHADER_RESOURCE.0 as u32;
        if small {
            desc.Width = desc.Width.div_ceil(4);
            desc.Height = desc.Height.div_ceil(4);
            desc.BindFlags |=
                windows::Win32::Graphics::Direct3D11::D3D11_BIND_RENDER_TARGET.0 as u32;
        }
        let (mut tex, mut view, mut target) = (None, None, None);
        unsafe {
            d.CreateTexture2D(&desc, None, Some(&mut tex))?;
            let tex = tex.context("motion texture")?;
            d.CreateShaderResourceView(&tex, None, Some(&mut view))?;
            if small {
                d.CreateRenderTargetView(&tex, None, Some(&mut target))?;
            }
            Ok(Self { tex, view, target })
        }
    }
}
pub(super) struct Effects {
    src: Surface,
    a: Surface,
    b: Surface,
    prev: Option<Surface>,
    vs: ID3D11VertexShader,
    ps: [ID3D11PixelShader; 3],
    params: Option<ID3D11Buffer>,
    last: std::time::Instant,
}
pub(super) fn apply(
    dev: &DirectXRendererDevices,
    res: &mut DirectXResources,
    sampler: &Option<ID3D11SamplerState>,
) -> Result<()> {
    let opts = *SETTINGS.lock().unwrap();
    if FAILED.load(Ordering::Relaxed) || opts.iter().enumerate().all(|(i, x)| i == 1 || *x == 0.) {
        res.neon = None;
        return Ok(());
    }
    let d = &dev.device;
    let ctx = &dev.device_context;
    let dst = res.render_target.as_ref().context("missing target")?;
    let mut desc = D3D11_TEXTURE2D_DESC::default();
    unsafe { dst.GetDesc(&mut desc) };
    if res.neon.is_none() {
        res.neon = Some(Effects {
            src: Surface::new(d, desc, false)?,
            a: Surface::new(d, desc, true)?,
            b: Surface::new(d, desc, true)?,
            prev: None,
            vs: create_vertex_shader(d, include_bytes!(concat!(env!("OUT_DIR"), "/screen.cso")))?,
            ps: [
                create_fragment_shader(
                    d,
                    include_bytes!(concat!(env!("OUT_DIR"), "/extract.cso")),
                )?,
                create_fragment_shader(d, include_bytes!(concat!(env!("OUT_DIR"), "/blur.cso")))?,
                create_fragment_shader(
                    d,
                    include_bytes!(concat!(env!("OUT_DIR"), "/composite.cso")),
                )?,
            ],
            params: create_constant_buffer::<[f32; 16]>(d)?,
            last: std::time::Instant::now(),
        });
    }
    let fx = res.neon.as_mut().unwrap();
    let mut data = [0f32; 16];
    data[..7].copy_from_slice(&opts[..7]);
    data[12] = opts[7];
    if opts[6] > 0. {
        if fx.prev.is_some() {
            data[7] = (-fx.last.elapsed().as_secs_f32() * 18.).exp();
        } else {
            fx.prev = Some(Surface::new(d, desc, false)?);
        }
    } else {
        fx.prev = None;
    }
    fx.last = std::time::Instant::now();
    let (w, h) = (desc.Width as f32, desc.Height as f32);
    data[8..12].copy_from_slice(&[1. / w, 1. / h, w, h]);
    update_buffer(ctx, fx.params.as_ref().context("motion constants")?, &data)?;
    unsafe {
        ctx.OMSetRenderTargets(None, None);
        ctx.CopyResource(&fx.src.tex, dst);
        ctx.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP);
        ctx.VSSetShader(&fx.vs, None);
        ctx.PSSetConstantBuffers(3, Some(slice::from_ref(&fx.params)));
        ctx.PSSetSamplers(0, Some(slice::from_ref(sampler)));
        ctx.OMSetBlendState(None, None, u32::MAX);
        let pass = |index: usize,
                    target: &Option<ID3D11RenderTargetView>,
                    input: Option<ID3D11ShaderResourceView>| {
            ctx.OMSetRenderTargets(Some(slice::from_ref(target)), None);
            ctx.PSSetShaderResources(
                4,
                Some(&[
                    fx.src.view.clone(),
                    input,
                    fx.prev.as_ref().and_then(|p| p.view.clone()),
                ]),
            );
            ctx.PSSetShader(&fx.ps[index], None);
            ctx.Draw(3, 0);
            ctx.PSSetShaderResources(4, Some(&[None, None, None]));
        };
        if opts[0] > 0. {
            set_viewport(ctx, (w / 4.).ceil(), (h / 4.).ceil());
            pass(0, &fx.a.target, None);
            pass(1, &fx.b.target, fx.a.view.clone());
        }
        set_viewport(ctx, w, h);
        pass(2, &res.render_target_view, fx.b.view.clone());
        if let Some(prev) = &fx.prev {
            ctx.CopyResource(&prev.tex, &fx.src.tex);
        }
    }
    Ok(())
}
