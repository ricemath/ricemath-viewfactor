function [out, err] = ricemath_viewfactor_call(name, varargin)
    % RICEMATH_VIEWFACTOR_CALL Broadcast real inputs and dispatch through the MEX gateway.
    % Copyright (c) 2026 Kevin J. Rice
    if any(strcmp(name, {'summation_remainder', 'gray_enclosure_heat_flows', ...
                         'sphere_to_triangle', 'polygon_view_factor'}))
        [out, err] = call_vectors(name, varargin{:});
        err = finish_error(err, nargout);
        return
    end
    shape = 0;
    use_single = false;
    for k = 1:numel(varargin)
        value = varargin{k};
        if ~isnumeric(value) || ~isreal(value) || issparse(value)
            if isstruct(value)
                out = ricemath_viewfactor_uncertain(name, varargin{:});
                err = [];
                return
            end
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
    [out, err] = ricemath_viewfactor_mex(name, varargin{:});
    err = finish_error(err, nargout);
end

function [out, err] = call_vectors(name, varargin)
    % CALL_VECTORS Convert precision without broadcasting slice arguments.
    first = 1 + strcmp(name, 'gray_enclosure_heat_flows');
    use_single = any(cellfun(@(x) isa(x, 'single'), varargin(first:end))) && ...
        ~strcmp(name, 'polygon_view_factor');
    for k = 1:numel(varargin)
        value = varargin{k};
        if ~isnumeric(value) || ~isreal(value) || issparse(value)
            error('ricemath:viewfactor:invalid_input', 'Inputs must be real dense numeric arrays');
        end
        if use_single && k >= first
            varargin{k} = single(value);
        else
            varargin{k} = double(value);
        end
    end
    [out, err] = ricemath_viewfactor_mex(name, varargin{:});
end

function err = finish_error(err, outputs)
    % FINISH_ERROR Render the core Display text and apply the requested output form.
    if isempty(err)
        return
    end
    if strcmp(err.kind_name, 'invalid_input')
        err.message = ['invalid input ' err.field ': ' err.reason];
    elseif strcmp(err.kind_name, 'no_value')
        err.message = ['no value: ' err.reason];
    else
        err.message = [err.kind_name ': ' err.reason];
    end
    if outputs < 2
        error(['ricemath:viewfactor:' err.kind_name], '%s', err.message);
    end
end
