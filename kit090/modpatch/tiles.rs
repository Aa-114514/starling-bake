// 微雕网格与「贪心盒分解」——注入为 crate::game::rustall_tiles 模块。
//
// 思路（与原版 LittleTiles 一致）：不逐格画 4096 个小立方体，而是把占用区域
// 合并成尽量少的轴对齐盒子。挖掉一格后，剩下的部分会是 3 个盒子
// （1×15、15×16、15×16×16 这类），盒子之间没有重叠面，所以不糊面、不闪烁。

pub const N: i32 = 16;
pub const CELLS: usize = 4096;

/// 16³ 占用位图：64 个 u64，一格一位。
#[derive(Clone, PartialEq, Eq)]
pub struct Grid {
    bits: [u64; 64],
}

fn index(x: i32, y: i32, z: i32) -> usize {
    ((y as usize) * 256 + (z as usize) * 16 + (x as usize)) / 64
}

fn mask(x: i32, y: i32, z: i32) -> u64 {
    let bit = ((y as usize) * 256 + (z as usize) * 16 + (x as usize)) % 64;
    1u64 << bit
}

impl Grid {
    pub fn new() -> Self {
        Grid { bits: [0; 64] }
    }

    pub fn full() -> Self {
        Grid { bits: [u64::MAX; 64] }
    }

    pub fn get(&self, x: i32, y: i32, z: i32) -> bool {
        if x < 0 || y < 0 || z < 0 || x >= N || y >= N || z >= N {
            return false;
        }
        self.bits[index(x, y, z)] & mask(x, y, z) != 0
    }

    pub fn set(&mut self, x: i32, y: i32, z: i32, on: bool) {
        if x < 0 || y < 0 || z < 0 || x >= N || y >= N || z >= N {
            return;
        }
        let i = index(x, y, z);
        let m = mask(x, y, z);
        if on {
            self.bits[i] |= m;
        } else {
            self.bits[i] &= !m;
        }
    }

    pub fn count(&self) -> usize {
        self.bits.iter().map(|w| w.count_ones() as usize).sum()
    }

    /// 4096 位占用表写成 512 字节；NBT 用 ByteArray 保存这一份即可。
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(512);
        for word in self.bits {
            out.extend(word.to_le_bytes());
        }
        out
    }

    /// 从 NBT ByteArray 恢复。长度或版本不对时交给调用方使用迁移默认。
    pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
        if bytes.len() != 512 {
            return None;
        }
        let mut bits = [0u64; 64];
        for (i, chunk) in bytes.chunks_exact(8).enumerate() {
            let raw: [u8; 8] = core::array::from_fn(|k| chunk[k]);
            bits[i] = u64::from_le_bytes(raw);
        }
        Some(Self { bits })
    }

    /// 对一个包含两次点击端点的闭区间添加或删除微格。
    pub fn edit_box(&mut self, a: Cell, b: Cell, add: bool) -> usize {
        let min = Cell::new(a.x.min(b.x), a.y.min(b.y), a.z.min(b.z));
        let max = Cell::new(a.x.max(b.x), a.y.max(b.y), a.z.max(b.z));
        let mut changed = 0;
        for y in min.y..=max.y {
            for z in min.z..=max.z {
                for x in min.x..=max.x {
                    if self.get(x, y, z) != add {
                        self.set(x, y, z, add);
                        changed += 1;
                    }
                }
            }
        }
        changed
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

impl Cell {
    pub fn new(x: i32, y: i32, z: i32) -> Self {
        Self {
            x: x.clamp(0, N - 1),
            y: y.clamp(0, N - 1),
            z: z.clamp(0, N - 1),
        }
    }

    /// LT 的 1/2/4/8/16 网格档位：在 16³ 存储网格上吸附到对应步长。
    pub fn snapped(self, grid: i32) -> Self {
        let step = (N / grid.clamp(1, N)).max(1);
        let snap = |v: i32| (v.clamp(0, N - 1) / step) * step;
        Self::new(snap(self.x), snap(self.y), snap(self.z))
    }
}

/// 一个轴对齐盒子，坐标是格（0..16）。
#[derive(Clone, Copy)]
pub struct Box3 {
    pub x0: i32,
    pub y0: i32,
    pub z0: i32,
    pub x1: i32,
    pub y1: i32,
    pub z1: i32,
}

impl Box3 {
    pub fn volume(&self) -> i32 {
        (self.x1 - self.x0) * (self.y1 - self.y0) * (self.z1 - self.z0)
    }
}

/// 贪心分解：沿 x 长条、再沿 y 铺面、再沿 z 拉厚。结果互不重叠且恰好覆盖占用格。
pub fn decompose(grid: &Grid) -> Vec<Box3> {
    let mut used = Grid::new();
    let mut out: Vec<Box3> = Vec::new();

    for y in 0..N {
        for z in 0..N {
            for x in 0..N {
                if !grid.get(x, y, z) || used.get(x, y, z) {
                    continue;
                }
                // 沿 x 延伸
                let mut x1 = x + 1;
                while x1 < N && grid.get(x1, y, z) && !used.get(x1, y, z) {
                    x1 += 1;
                }
                // 沿 y 铺面
                let mut y1 = y + 1;
                'y: while y1 < N {
                    for xx in x..x1 {
                        if !grid.get(xx, y1, z) || used.get(xx, y1, z) {
                            break 'y;
                        }
                    }
                    y1 += 1;
                }
                // 沿 z 拉厚
                let mut z1 = z + 1;
                'z: while z1 < N {
                    for yy in y..y1 {
                        for xx in x..x1 {
                            if !grid.get(xx, yy, z1) || used.get(xx, yy, z1) {
                                break 'z;
                            }
                        }
                    }
                    z1 += 1;
                }
                for yy in y..y1 {
                    for zz in z..z1 {
                        for xx in x..x1 {
                            used.set(xx, yy, zz, true);
                        }
                    }
                }
                out.push(Box3 { x0: x, y0: y, z0: z, x1, y1, z1 });
            }
        }
    }
    out
}

/// 盒子的某个方向是否需要画面。
/// 0 down(+y-), 1 up(+y+), 2 north(-z), 3 south(+z), 4 west(-x), 5 east(+x)
/// 整个面都贴着另一个占用格时是内部面，不画。
pub fn exposed(grid: &Grid, b: &Box3, dir: usize) -> bool {
    match dir {
        0 => {
            for z in b.z0..b.z1 {
                for x in b.x0..b.x1 {
                    if !grid.get(x, b.y0 - 1, z) {
                        return true;
                    }
                }
            }
            false
        }
        1 => {
            for z in b.z0..b.z1 {
                for x in b.x0..b.x1 {
                    if !grid.get(x, b.y1, z) {
                        return true;
                    }
                }
            }
            false
        }
        2 => {
            for y in b.y0..b.y1 {
                for x in b.x0..b.x1 {
                    if !grid.get(x, y, b.z0 - 1) {
                        return true;
                    }
                }
            }
            false
        }
        3 => {
            for y in b.y0..b.y1 {
                for x in b.x0..b.x1 {
                    if !grid.get(x, y, b.z1) {
                        return true;
                    }
                }
            }
            false
        }
        4 => {
            for y in b.y0..b.y1 {
                for z in b.z0..b.z1 {
                    if !grid.get(b.x0 - 1, y, z) {
                        return true;
                    }
                }
            }
            false
        }
        _ => {
            for y in b.y0..b.y1 {
                for z in b.z0..b.z1 {
                    if !grid.get(b.x1, y, z) {
                        return true;
                    }
                }
            }
            false
        }
    }
}

/// 测试样本：整块 16³ 只挖掉西北下角那一格。
/// 分解结果正好是 3 个盒子（15×16×16、1×16×15、1×15×1），
/// 与「挖掉一个方块后变成三个方块」的原版行为一致。
pub fn demo_grid() -> Grid {
    let mut g = Grid::full();
    g.set(0, 0, 0, false);
    g
}

/// 幽灵落点用的坐标：给定命中点在本方块内的格坐标，返回该格
/// 对应的「格子下角」在世界中的位置（0..1 相对本方块），
/// 供放置预览与碰撞外框使用。
pub fn cell_origin(x: i32, y: i32, z: i32) -> Option<[f32; 3]> {
    if !(0..N).contains(&x) || !(0..N).contains(&y) || !(0..N).contains(&z) {
        return None;
    }
    Some([
        x as f32 / N as f32,
        y as f32 / N as f32,
        z as f32 / N as f32,
    ])
}

/// 由世界坐标的小数部分换算格坐标（16 分之一）。
pub fn cell_at_fraction(fx: f64, fy: f64, fz: f64) -> Option<(i32, i32, i32)> {
    let conv = |f: f64| -> Option<i32> {
        if !(0.0..1.0).contains(&f) {
            return None;
        }
        Some((f * N as f64).floor() as i32)
    };
    Some((conv(fx)?, conv(fy)?, conv(fz)?))
}
/// A closed box of cells between two clicked corners.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Area {
    pub min: Cell,
    pub max: Cell,
}

impl Area {
    pub fn new(a: Cell, b: Cell) -> Self {
        Self {
            min: Cell::new(a.x.min(b.x), a.y.min(b.y), a.z.min(b.z)),
            max: Cell::new(a.x.max(b.x), a.y.max(b.y), a.z.max(b.z)),
        }
    }

    pub fn cells(self) -> impl Iterator<Item = Cell> {
        (self.min.y..=self.max.y).flat_map(move |y| {
            (self.min.z..=self.max.z)
                .flat_map(move |z| (self.min.x..=self.max.x).map(move |x| Cell::new(x, y, z)))
        })
    }
}

impl Grid {
    pub fn without(&self, other: &Self) -> Self {
        let mut out = Self::new();
        for (i, word) in self.bits.iter().enumerate() {
            out.bits[i] = word & !other.bits[i];
        }
        out
    }

    pub fn intersect(&self, other: &Self) -> Self {
        let mut out = Self::new();
        for (i, word) in self.bits.iter().enumerate() {
            out.bits[i] = word & other.bits[i];
        }
        out
    }

    pub fn or(&self, other: &Self) -> Self {
        let mut out = Self::new();
        for (i, word) in self.bits.iter().enumerate() {
            out.bits[i] = word | other.bits[i];
        }
        out
    }
}
