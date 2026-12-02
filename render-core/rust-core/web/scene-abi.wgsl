// ABI v1: storage arrays, little-endian host encoding.
struct Triangle { a: vec4<f32>, b: vec4<f32>, c: vec4<f32>, ids: vec4<u32> }
struct Node { lower: vec4<f32>, upper: vec4<f32>, links: vec4<u32> }
struct Material { base_roughness: vec4<f32>, emission: vec3<f32>, flags: u32 }
struct Light { center_half_x: vec4<f32>, radiance_half_z: vec4<f32> }
// Node links: left,right,first,count. count>0 denotes leaf.
// Triangle ids: material,object,reserved,reserved.
