"""Render the atlas's georeferenced, unlabeled world map.

Run with Python 3, Pillow and NumPy: python scripts/build_basemap.py
Source rasters and vectors are downloaded to the OS temporary directory.

Coordinate bounds are -180..180 longitude and 85..-65 latitude, fitted
linearly to 2400 x 1200 pixels. Keep this transform in sync with the web map.
Country and lake geometry: Natural Earth, 1:50m, public domain.
Night lights: NASA Earth Observatory, 2016 Black Marble global composite.
Image processing by Joshua Stevens, using Suomi NPP VIIRS data from
Miguel Román, NASA Goddard Space Flight Center.
"""

import json
from pathlib import Path
from tempfile import gettempdir
from urllib.request import Request, urlopen

import numpy as np
from PIL import Image, ImageDraw, ImageFilter


SIZE = (2400, 1200)
WEST, EAST, NORTH, SOUTH = -180.0, 180.0, 85.0, -65.0
CACHE = Path(gettempdir()) / "rsd-geo-cache"
OUTPUT = Path(__file__).resolve().parents[1] / "assets" / "world-markets.webp"
NE = "https://raw.githubusercontent.com/nvkelso/natural-earth-vector/v5.1.2/geojson/"
NASA = "https://assets.science.nasa.gov/content/dam/science/esd/eo/images/imagerecords/144000/"
SOURCES = {
    "countries.geojson": NE + "ne_50m_admin_0_countries.geojson",
    "lakes.geojson": NE + "ne_50m_lakes.geojson",
    "lights.jpg": NASA + "144897/BlackMarble_2016_01deg_gray.jpg",
    "color.jpg": NASA + "144898/BlackMarble_2016_01deg.jpg",
}


def fetch(name):
    path = CACHE / name
    if not path.is_file():
        request = Request(SOURCES[name], headers={"User-Agent": "RelevantSearchDirectoryAtlas/1.0"})
        with urlopen(request, timeout=120) as response:
            contents = response.read()
        path.write_bytes(contents)
    return path


def xy(lon, lat, scale=1):
    return ((lon-WEST)/(EAST-WEST)*SIZE[0]*scale, (NORTH-lat)/(NORTH-SOUTH)*SIZE[1]*scale)


def vector_masks():
    scale = 2
    size = tuple(n*scale for n in SIZE)
    land = Image.new("L", size)
    boundaries = Image.new("L", size)
    fill = ImageDraw.Draw(land)
    stroke = ImageDraw.Draw(boundaries)
    for name, value in (("countries.geojson", 255), ("lakes.geojson", 0)):
        data = json.loads(fetch(name).read_text(encoding="utf-8"))
        for feature in data["features"]:
            geometry = feature["geometry"]
            polygons = geometry["coordinates"]
            if geometry["type"] == "Polygon":
                polygons = [polygons]
            for polygon in polygons:
                for i, ring in enumerate(polygon):
                    points = [xy(*coord[:2], scale) for coord in ring]
                    fill.polygon(points, fill=value if i == 0 else 255-value)
                    if name == "countries.geojson":
                        stroke.line(points, fill=255, width=2)
    downsample = Image.Resampling.LANCZOS
    return land.resize(SIZE, downsample), boundaries.resize(SIZE, downsample)


def geographic_crop(image):
    w,h = image.size
    box = (0, (90-NORTH)/180*h, w, (90-SOUTH)/180*h)
    return image.resize(SIZE, Image.Resampling.LANCZOS, box=box)


def unit(image):
    return np.asarray(image, dtype=np.float32) / 255.0


def render():
    CACHE.mkdir(exist_ok=True)
    mask_image, border_image = vector_masks()
    mask = unit(mask_image)
    border = unit(border_image)
    # The two NASA rasters are registered. Grayscale isolates the urban light
    # signal; the blue color channel retains the dark geographic background.
    night = geographic_crop(Image.open(fetch("color.jpg")).convert("RGB"))
    lights_image = geographic_crop(Image.open(fetch("lights.jpg")).convert("L"))
    blue = np.asarray(night.getchannel("B"), dtype=np.float32)
    low = np.asarray(night.getchannel("B").filter(ImageFilter.GaussianBlur(8)), dtype=np.float32)
    shade = np.clip((blue-low)*0.028 + blue*0.004, -0.7, 0.9)

    y,x = np.mgrid[:SIZE[1], :SIZE[0]]
    west = np.cos(2*np.pi*(x/SIZE[0]-.46))
    north = np.cos(2*np.pi*(y/SIZE[1]-.36))
    illumination = (.45 + .25*west + .3*north).astype(np.float32)
    def ramp(base, variation, factor):
        return np.array(base,dtype=np.float32) + factor[...,None]*np.array(variation,dtype=np.float32)

    ocean = ramp([3,11,23], [5,11,15], illumination)
    land = ramp([17,43,69], [20,52,66], shade+.42*illumination)
    surface = ocean*(1-mask[...,None]) + land*mask[...,None]
    # Fine repeatable engraving, with coast and international boundary strokes
    # derived directly from the polygon masks.
    rng = np.random.default_rng(21)
    grain = rng.standard_normal(mask.shape, dtype=np.float32)
    hatch = np.sin(2*np.pi*(x+y*.48)/4.9)
    surface += (grain*(.7+1.15*mask) + .8*hatch*mask)[...,None]
    halo = np.maximum(unit(mask_image.filter(ImageFilter.GaussianBlur(6))) - mask, 0)
    coast = np.maximum(unit(mask_image.filter(ImageFilter.MaxFilter(3))) - mask, 0)
    surface += ramp([0,0,0], [2,25,35],halo)
    surface += ramp([0,0,0], [23,63,74],coast)
    surface += ramp([0,0,0], [28,37,38],border*mask)

    grid = Image.new("L",SIZE)
    lines = ImageDraw.Draw(grid)
    for lon in range(-180,181,15):
        x0,_ = xy(lon,0)
        lines.line((x0,0,x0,SIZE[1]), fill=255)
    for lat in range(-60,86,15):
        _,y0 = xy(0,lat)
        lines.line((0,y0,SIZE[0],y0), fill=255)
    surface += ramp([0,0,0], [6,10,13],unit(grid))

    light = np.asarray(lights_image,dtype=np.float32)
    strength = np.clip((light-1)/245,0,1)**.55
    glow = unit(Image.fromarray((strength*255).astype("uint8")).filter(ImageFilter.GaussianBlur(2.4)))
    surface += ramp([0,0,0], [68,38,2], glow)
    warm = ramp([204,123,37], [51,103,136],strength)
    surface = surface*(1-strength[...,None]) + warm*strength[...,None]
    image = Image.fromarray(np.clip(surface,0,255).astype("uint8"))
    image.save(OUTPUT, quality=90, method=6)

    assert xy(WEST,NORTH) == (0,0) and xy(EAST,SOUTH) == SIZE
    assert xy(0,10) == (SIZE[0]/2,SIZE[1]/2)
    for lon,lat in [(-100,40), (31,29), (45,25), (77,23), (135,-25)]:
        assert mask_image.getpixel(tuple(map(int,xy(lon,lat)))) > 200
    for lon,lat in [(-35,0), (-130,-30), (75,-35)]:
        assert mask_image.getpixel(tuple(map(int,xy(lon,lat)))) < 10
    print(f"{OUTPUT.name}: {image.width} x {image.height}, {OUTPUT.stat().st_size:,} bytes")


if __name__ == "__main__":
    render()
