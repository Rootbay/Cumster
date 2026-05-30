import { useEffect, useRef } from 'react';
import * as THREE from 'three';

const vertexShader = `
  attribute float size;
  attribute vec3 customColor;
  varying vec3 vColor;
  varying float vOpacity;
  uniform float time;
  uniform vec2 mouse;
  
  void main() {
    vColor = customColor;
    vec3 new_position = position;
    
    float dist = distance(position.xy, mouse);
    if (dist < 0.6) {
      float zDisplacement = pow(0.6 - dist, 2.0);
      new_position.z += zDisplacement * 100.0;
    }
    
    vOpacity = sin(time * 0.5 + position.x * 0.01 + position.y * 0.01) * 0.5 + 0.5;
    vOpacity *= (1.0 - smoothstep(0.0, 300.0, length(position.xy)));
    
    vec4 mvPosition = modelViewMatrix * vec4(new_position, 1.0);
    gl_PointSize = size * (300.0 / -mvPosition.z);
    gl_Position = projectionMatrix * mvPosition;
  }
`;

const fragmentShader = `
  uniform vec3 color1;
  uniform vec3 color2;
  varying vec3 vColor;
  varying float vOpacity;
  
  void main() {
    vec2 center = 2.0 * gl_PointCoord - 1.0;
    float dist = length(center);
    if (dist > 1.0) discard;
    
    float alpha = 1.0 - smoothstep(0.0, 1.0, dist);
    alpha *= min(vOpacity * 2.0, 1.0);
    
    vec3 finalColor = mix(color1, color2, alpha);
    gl_FragColor = vec4(finalColor, alpha * 0.8);
  }
`;

export default function ParticleBackground() {
  const containerRef = useRef<HTMLDivElement>(null);
  const mouseRef = useRef({ x: 0, y: 0, targetX: 0, targetY: 0 });
  const rendererRef = useRef<THREE.WebGLRenderer | null>(null);
  const rafRef = useRef<number>(0);

  useEffect(() => {
    if (!containerRef.current) return;

    const container = containerRef.current;
    const width = window.innerWidth;
    const height = window.innerHeight;

    // Scene setup
    const scene = new THREE.Scene();
    scene.background = new THREE.Color(0x000000);

    const camera = new THREE.PerspectiveCamera(75, width / height, 0.1, 1000);
    camera.position.z = 150;

    const renderer = new THREE.WebGLRenderer({ antialias: true });
    renderer.setSize(width, height);
    renderer.setPixelRatio(Math.min(window.devicePixelRatio, 2));
    renderer.domElement.style.width = '100%';
    renderer.domElement.style.height = '100%';
    renderer.domElement.style.display = 'block';
    container.appendChild(renderer.domElement);
    rendererRef.current = renderer;

    // Particle geometry
    const particleCount = 2000;
    const positions = new Float32Array(particleCount * 3);
    const colors = new Float32Array(particleCount * 3);
    const sizes = new Float32Array(particleCount);

    const color1 = new THREE.Color(0xffffff);
    const color2 = new THREE.Color(0x888888);

    for (let i = 0; i < particleCount; i++) {
      // Spiral distribution
      const i3 = i * 3;
      const angle = i * 0.1;
      const radius = 5 + i * 0.08;
      
      positions[i3] = Math.cos(angle) * radius + (Math.random() - 0.5) * 20;
      positions[i3 + 1] = Math.sin(angle) * radius + (Math.random() - 0.5) * 20;
      positions[i3 + 2] = (Math.random() - 0.5) * 50;

      const mixedColor = color1.clone().lerp(color2, Math.random());
      colors[i3] = mixedColor.r;
      colors[i3 + 1] = mixedColor.g;
      colors[i3 + 2] = mixedColor.b;

      sizes[i] = 1.5 + Math.random() * 2;
    }

    const geometry = new THREE.BufferGeometry();
    geometry.setAttribute('position', new THREE.BufferAttribute(positions, 3));
    geometry.setAttribute('customColor', new THREE.BufferAttribute(colors, 3));
    geometry.setAttribute('size', new THREE.BufferAttribute(sizes, 1));

    const material = new THREE.ShaderMaterial({
      uniforms: {
        time: { value: 0 },
        mouse: { value: new THREE.Vector2(0, 0) },
        color1: { value: new THREE.Color(0xFF4500) },
        color2: { value: new THREE.Color(0xcccccc) },
      },
      vertexShader,
      fragmentShader,
      transparent: true,
      blending: THREE.AdditiveBlending,
      depthWrite: false,
    });

    const particles = new THREE.Points(geometry, material);
    scene.add(particles);

    // Mouse tracking
    const onMouseMove = (e: MouseEvent) => {
      mouseRef.current.targetX = (e.clientX / window.innerWidth) * 2 - 1;
      mouseRef.current.targetY = -(e.clientY / window.innerHeight) * 2 + 1;
    };
    window.addEventListener('mousemove', onMouseMove);

    // Animation loop
    let time = 0;
    const animate = () => {
      rafRef.current = requestAnimationFrame(animate);
      time += 0.016;

      // Smooth mouse lerp
      mouseRef.current.x += (mouseRef.current.targetX - mouseRef.current.x) * 0.05;
      mouseRef.current.y += (mouseRef.current.targetY - mouseRef.current.y) * 0.05;

      // Scale mouse for shader (-200 to 200 range roughly)
      material.uniforms.mouse.value.set(
        mouseRef.current.x * 200,
        mouseRef.current.y * 200
      );
      material.uniforms.time.value = time;

      // Gentle camera sway
      camera.position.x += (mouseRef.current.x * 10 - camera.position.x) * 0.02;
      camera.position.y += (mouseRef.current.y * 5 - camera.position.y) * 0.02;
      camera.lookAt(0, 0, 0);

      // Rotate particles slowly
      particles.rotation.z += 0.0002;

      renderer.render(scene, camera);
    };
    animate();

    // Resize handler
    const onResize = () => {
      const w = window.innerWidth;
      const h = window.innerHeight;
      camera.aspect = w / h;
      camera.updateProjectionMatrix();
      renderer.setSize(w, h);
    };
    window.addEventListener('resize', onResize);

    return () => {
      cancelAnimationFrame(rafRef.current);
      window.removeEventListener('mousemove', onMouseMove);
      window.removeEventListener('resize', onResize);
      renderer.dispose();
      geometry.dispose();
      material.dispose();
      if (container.contains(renderer.domElement)) {
        container.removeChild(renderer.domElement);
      }
    };
  }, []);

  return (
    <div
      ref={containerRef}
      style={{
        position: 'fixed',
        top: 0,
        left: 0,
        width: '100vw',
        height: '100vh',
        zIndex: 0,
        pointerEvents: 'none',
      }}
    />
  );
}
