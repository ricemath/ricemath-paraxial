% Example Use metres for lengths and radians for angles.
% Copyright (c) 2026 Kevin J. Rice

matrix = ricemath.paraxial.thin_lens(0.1);
fprintf('Lens C: %.12g 1/m\n', matrix.c);
zr = ricemath.paraxial.rayleigh_range(0.001, 1e-6, 1);
fprintf('Rayleigh range: %.12g m\n', zr);
q = ricemath.paraxial.transform_q(matrix, struct('re', 0, 'im', zr));
fprintf('Output q: %.12g + %.12g i m\n', q.re, q.im);
waist = ricemath.paraxial.cavity_waist(1, 1, 1, 1e-6);
fprintf('Cavity waist: %.12g m at %.12g m\n', waist.radius, waist.position);
image = ricemath.paraxial.thin_lens_image(0.1, 0.3);
fprintf('Image: %.12g m; magnification %.12g\n', image.distance, image.magnification);
[result, err] = ricemath.paraxial.thin_lens(0);
fprintf('Error: %s; field %s; status %.12g\n', err.kind_name, err.field, err.status);
