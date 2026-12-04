function out = ricemath_viewfactor_call(name, varargin)
    % RICEMATH_VIEWFACTOR_CALL Broadcast real inputs and dispatch through the MEX gateway.
    % Copyright (c) 2026 Kevin J. Rice
    shape = 0;
    use_single = false;
    for k = 1:numel(varargin)
        value = varargin{k};
        if ~isnumeric(value) || ~isreal(value) || issparse(value)
            error('ricemath:viewfactor:invalid_input', 'Inputs must be real dense numeric arrays');
        end
        try
            shape = bsxfun(@plus, shape, zeros(size(value)));
        catch
            error('ricemath:viewfactor:invalid_input', 'Input shapes cannot broadcast');
        end
        use_single = use_single || isa(value, 'single');
    end
    for k = 1:numel(varargin)
        value = varargin{k};
        dims = size(value);
        dims(end + 1:ndims(shape)) = 1;
        repeats = size(shape) ./ dims;
        repeats(dims == 0) = 1;
        if use_single && ~(strcmp(name, 'shielded_plates_exchange') && k == 4)
            value = single(value);
        else
            value = double(value);
        end
        varargin{k} = repmat(value, repeats);
    end
    out = ricemath_viewfactor_mex(name, varargin{:});
end
