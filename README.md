# `XrProjection` gives mirrored frustum corners, so sun shadows are missing at the edge of an eye's view

A minimal replication for [`bevy_mod_xr`](https://github.com/awtterpip/bevy_oxr) 0.6.0 with Bevy 0.19. It needs no headset
and no OpenXR runtime.

```
cargo run
```

It draws one asymmetric eye (54° left, 40° right, 44° up, 55° down) to a picture, twice: with `XrProjection` as it is,
and with the same projection whose `get_frustum_corners` is put right. A wall fills the view, and a plate behind the
camera keeps the sun off all of it, so nothing should be lit.

![Left: XrProjection, the lower left corner of the wall is lit. Right: with the right corners, none of it is.](result.png)

Left, `XrProjection`: 5.75% of the wall is lit. Right, with the right corners: none. Vulkan and DirectX 12 give the same
(Windows 11; pick one with `WGPU_BACKEND=vulkan` or `dx12`).

It also prints the corners for the distances that Bevy asks with, and where the projection itself draws each of them.
The corners of a view should be drawn at the corners of the picture, which are at ±1:

```
get_frustum_corners(-0.5, -10.0), the far four, and where the projection itself draws them (x, y from -1 to 1):
  bottom right  gives [-8.39, 14.28, -10.00], drawn at [-0.51, 1.39]   should be [8.39, -14.28, -10.00], drawn at [1.00, -1.00]
  top right     gives [-8.39, -9.66, -10.00], drawn at [-0.51, -0.61]   should be [8.39, 9.66, -10.00], drawn at [1.00, 1.00]
  top left      gives [13.76, -9.66, -10.00], drawn at [1.49, -0.61]   should be [-13.76, 9.66, -10.00], drawn at [-1.00, 1.00]
  bottom left   gives [13.76, 14.28, -10.00], drawn at [1.49, 1.39]   should be [-13.76, -14.28, -10.00], drawn at [-1.00, -1.00]
```
