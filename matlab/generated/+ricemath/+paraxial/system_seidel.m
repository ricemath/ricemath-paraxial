function [result, err] = system_seidel(curvatures, indices, gaps, ...
                                 marginal, chief)
% SYSTEM_SEIDEL Add the five Seidel sums of all surfaces of a system.
% Usage: result = ricemath.paraxial.system_seidel(curvatures, indices, gaps, marginal, chief)
% Inputs: real vectors curvatures, indices and gaps (one number per entry, any length);
% marginal and chief are structs with scalar height and slope.
% Outputs: struct with scalar spherical, coma, astigmatism, petzval, distortion;
% single when an input is single.
% Errors: ricemath:paraxial:<kind>, with the C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    lists = {curvatures, indices, gaps};
    names = {'curvatures', 'indices', 'gaps'};
    narrow = false;
    flat = cell(1, 3);
    for k = 1:3
        value = lists{k};
        assert((isa(value, 'double') || isa(value, 'single')) && ...
               isreal(value) && ~issparse(value) && (isvector(value) || isempty(value)), ...
               'ricemath:paraxial:invalid_input', 'Expected a real vector: %s', names{k});
        narrow = narrow || isa(value, 'single');
        flat{k} = double(value(:)).';
    end
    rays = zeros(1, 4);
    given = {marginal, chief};
    for k = 1:2
        ray = given{k};
        assert(isstruct(ray) && isscalar(ray) && isfield(ray, 'height') ...
               && isfield(ray, 'slope'), ...
               'ricemath:paraxial:invalid_input', 'Expected a struct with height and slope');
        assert((isa(ray.height, 'double') || isa(ray.height, 'single')) && ...
               (isa(ray.slope, 'double') || isa(ray.slope, 'single')) && ...
               isreal(ray.height) && isreal(ray.slope) && isscalar(ray.height) && ...
               isscalar(ray.slope), ...
               'ricemath:paraxial:invalid_input', 'Expected real scalar height and slope');
        narrow = narrow || isa(ray.height, 'single') || isa(ray.slope, 'single');
        rays(2 * k - 1:2 * k) = double([ray.height, ray.slope]);
    end
    row = [cellfun(@numel, flat), flat{:}, rays];
    [data, err] = ricemath_paraxial_mex('system_seidel', row, narrow);
    if ~isempty(err)
        result = [];
        if nargout < 2
            error(['ricemath:paraxial:' err.kind_name], '%s', err.message);
        end
        return
    end
    fields = {'spherical', 'coma', 'astigmatism', 'petzval', 'distortion'};
    result = struct();
    for k = 1:5
        result.(fields{k}) = data(k);
        if narrow
            result.(fields{k}) = single(data(k));
        end
    end
end
